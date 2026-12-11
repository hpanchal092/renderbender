use std::{error::Error, f32::consts::FRAC_PI_2, fs, time::Instant};

use glam::{Mat4, Vec3};
use renderbender::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::render,
    scene::Scene,
    shapes::{Mesh, Plane},
};

pub struct SceneSpec {
    pub name: &'static str,
    pub base_center: Vec3,
    pub scale: f32,
    pub eye: Vec3,
    pub target: Vec3,
    pub vfov: f32,
    pub model_color: Color,
    pub floor_color: Color,
    pub backdrop_color: Color,
    pub rim_color: Color,
}

struct Options {
    use_bvh: bool,
    width: u32,
    height: u32,
    repeat: u32,
}

impl Options {
    fn parse(name: &str) -> Result<Option<Self>, Box<dyn Error>> {
        let mut options = Self {
            use_bvh: true,
            width: 64,
            height: 40,
            repeat: 1,
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--no-bvh" => options.use_bvh = false,
                "--size" => {
                    let size = args.next().ok_or("--size requires WIDTHxHEIGHT")?;
                    let (width, height) =
                        size.split_once('x').ok_or("--size requires WIDTHxHEIGHT")?;
                    options.width = width.parse()?;
                    options.height = height.parse()?;
                }
                "--repeat" => {
                    options.repeat = args.next().ok_or("--repeat requires a count")?.parse()?;
                }
                "--help" | "-h" => {
                    println!("Usage: {name} [--no-bvh] [--size WIDTHxHEIGHT] [--repeat COUNT]");
                    println!("Defaults: BVH on, 64x40, one render");
                    return Ok(None);
                }
                _ => return Err(format!("unknown argument {arg:?}; see --help").into()),
            }
        }
        if options.width == 0 || options.height == 0 || options.repeat == 0 {
            return Err("width, height, and repeat count must be positive".into());
        }
        Ok(Some(options))
    }
}

fn build_scene(spec: &SceneSpec, use_bvh: bool) -> Scene {
    let mut scene = Scene::new(spec.backdrop_color, 0.20);
    let model = scene.add_material(Material::glossy(spec.model_color, Color::gray(85), 28));
    let floor = scene.add_material(Material::matte(spec.floor_color));
    let backdrop = scene.add_material(Material::matte(spec.backdrop_color));

    let asset = format!("assets/{}.obj", spec.name);
    let mut mesh = Mesh::load_obj_from_path(&asset, model);
    // The attached OBJ exports have -Z up. Rotate to Y-up, center the base, and scale.
    let placement = Mat4::from_scale(Vec3::splat(spec.scale))
        * Mat4::from_translation(-spec.base_center)
        * Mat4::from_rotation_x(FRAC_PI_2);
    mesh.transform(placement);
    mesh.set_use_bvh(use_bvh);
    scene.add_shape(mesh);

    scene.add_shape(Plane::from_point_normal(Vec3::ZERO, Vec3::Y, floor));
    scene.add_shape(Plane::from_point_normal(
        Vec3::NEG_Z * 4.5,
        Vec3::Z,
        backdrop,
    ));

    // Warm key above the left shoulder, soft cool fill, and a colored rim behind the model.
    scene.add_light(Light::new(
        Vec3::new(-3.7, 5.5, 3.8),
        Color::new(0.83, 0.75, 0.65),
    ));
    scene.add_light(Light::new(
        Vec3::new(4.5, 2.8, 4.0),
        Color::new(0.20, 0.26, 0.34),
    ));
    scene.add_light(Light::new(Vec3::new(1.4, 4.2, -2.55), spec.rim_color));
    scene
}

pub fn run(spec: SceneSpec) -> Result<(), Box<dyn Error>> {
    let Some(options) = Options::parse(spec.name)? else {
        return Ok(());
    };
    let name = spec.name;
    let Options {
        use_bvh,
        width,
        height,
        repeat,
    } = options;
    let bvh = if use_bvh { "on" } else { "off" };
    let mt = if cfg!(feature = "multithreading") {
        "on"
    } else {
        "off"
    };

    // Initialize the Rayon pool outside the timed region.
    #[cfg(feature = "multithreading")]
    let workers = rayon::current_num_threads();
    #[cfg(not(feature = "multithreading"))]
    let workers = 1;

    println!("{name} {width}x{height} | multithreading {mt} ({workers} workers) | BVH {bvh}");
    let scene = build_scene(&spec, use_bvh);
    let mut film = Film::new(width, height);
    let camera = Camera::new(spec.eye, spec.target, Vec3::Y, spec.vfov, film.aspect());

    let mut total_secs = 0.0;
    for index in 1..=repeat {
        let start = Instant::now();
        render(&camera, &mut film, &scene);
        let elapsed = start.elapsed().as_secs_f64();
        total_secs += elapsed;
        println!("Render {index}/{repeat}: {elapsed:.3} s");
    }
    if repeat > 1 {
        println!("Mean render time: {:.3} s", total_secs / f64::from(repeat));
    }

    let output_dir = format!("pics/examples/{name}");
    fs::create_dir_all(&output_dir)?;
    let output = format!("{output_dir}/{name}_mt-{mt}_bvh-{bvh}_{width}x{height}.png");
    film.save(&output);
    println!("Wrote {output}");
    Ok(())
}
