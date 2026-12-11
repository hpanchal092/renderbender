use std::{collections::HashMap, fs};

use glam::{Mat4, Vec2, Vec3};

use crate::{
    material::MaterialId,
    ray::Ray,
    shapes::{
        Hit, Shape,
        bvh::{self, BvhHit, Node},
        triangle::Triangle,
    },
};

pub struct Mesh {
    vertices: Vec<Vec3>,  // the vertex table: one point per vertex
    faces: Vec<[u32; 3]>, // the index table: three vertex indices per face
    normals: Vec<Vec3>,   // vertex normals, one for each vertex
    uvs: Vec<Vec2>,       // texture coords, one per vertex, or empty if the mesh has none
    material: MaterialId, // index into the scene's materials
    bvh: Node,
    use_bvh: bool,
}

impl Mesh {
    // panics if the file can't be read or is malformed.
    pub fn load_obj_from_path(path: &str, material: MaterialId) -> Mesh {
        let src = fs::read_to_string(path).expect("failed to read obj file");

        let mut positions: Vec<Vec3> = Vec::new();
        let mut tex_coords: Vec<Vec2> = Vec::new();
        let mut obj_normals: Vec<Vec3> = Vec::new();

        let mut mesh = Mesh {
            vertices: Vec::new(),
            faces: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            material,
            bvh: Node::build(&[], &mut []),
            use_bvh: true,
        };
        // (v, vt, vn) as 0-based indices into the obj tables -> mesh vertex index
        let mut unique: HashMap<(usize, Option<usize>, Option<usize>), u32> = HashMap::new();
        let mut missing_normals = false;

        for line in src.lines() {
            let mut parts = line.split_whitespace();

            match parts.next() {
                Some("v") => {
                    let n: Vec<f32> = parts.map(|x| x.parse().unwrap()).collect();
                    positions.push(Vec3::new(n[0], n[1], n[2]));
                }
                Some("vt") => {
                    let n: Vec<f32> = parts.map(|x| x.parse().unwrap()).collect();
                    tex_coords.push(Vec2::new(n[0], n[1]));
                }
                Some("vn") => {
                    let n: Vec<f32> = parts.map(|x| x.parse().unwrap()).collect();
                    obj_normals.push(Vec3::new(n[0], n[1], n[2]).normalize_or_zero());
                }
                Some("f") => {
                    let corners: Vec<&str> = parts.collect();
                    assert_eq!(corners.len(), 3, "only triangular faces are supported");

                    let mut face = [0u32; 3];
                    for (slot, corner) in face.iter_mut().zip(&corners) {
                        // 1-based "v/vt/vn" -> 0-based, with missing or empty parts as None
                        let idx: Vec<Option<usize>> = corner
                            .split('/')
                            .map(|i| i.parse::<usize>().ok().map(|i| i - 1))
                            .collect();
                        let v = idx[0].unwrap();
                        let vt = idx.get(1).copied().flatten();
                        let vn = idx.get(2).copied().flatten();
                        missing_normals |= vn.is_none();

                        *slot = *unique.entry((v, vt, vn)).or_insert_with(|| {
                            mesh.vertices.push(positions[v]);
                            mesh.uvs.push(vt.map_or(Vec2::ZERO, |i| tex_coords[i]));
                            mesh.normals.push(vn.map_or(Vec3::ZERO, |i| obj_normals[i]));
                            (mesh.vertices.len() - 1) as u32
                        });
                    }
                    mesh.faces.push(face);
                }
                _ => {} // comments, o, g, s, usemtl, mtllib, ... are ignored
            }
        }

        if tex_coords.is_empty() {
            mesh.uvs.clear();
        }
        if missing_normals {
            mesh.compute_vertex_normals();
        }
        mesh.rebuild_bvh();

        mesh
    }

    pub fn new(vertices: Vec<Vec3>, faces: Vec<[u32; 3]>, material: MaterialId) -> Mesh {
        assert!(
            faces
                .iter()
                .flatten()
                .all(|&v| (v as usize) < vertices.len()),
            "face references a vertex index out of range"
        );

        let mut mesh = Mesh {
            vertices,
            faces,
            normals: Vec::new(),
            uvs: Vec::new(),
            material,
            bvh: Node::build(&[], &mut []),
            use_bvh: true,
        };
        mesh.compute_vertex_normals();
        mesh.rebuild_bvh();
        mesh
    }

    // moves the mesh with matrix m, for placing a loaded model in the scene.
    pub fn transform(&mut self, m: Mat4) {
        let normal_m = m.inverse().transpose();
        for v in &mut self.vertices {
            *v = m.transform_point3(*v);
        }
        for n in &mut self.normals {
            *n = normal_m.transform_vector3(*n).normalize_or_zero();
        }
        self.rebuild_bvh();
    }

    // with the bvh off every ray tests every face
    pub fn set_use_bvh(&mut self, on: bool) {
        self.use_bvh = on;
    }

    fn rebuild_bvh(&mut self) {
        self.bvh = Node::build(&self.vertices, &mut self.faces);
    }

    fn triangle(&self, idx: usize) -> Triangle {
        // the three points of triangle t
        let [i, j, k] = self.faces[idx];

        Triangle::new(
            self.vertices[i as usize],
            self.vertices[j as usize],
            self.vertices[k as usize],
        )
    }

    pub fn compute_vertex_normals(&mut self) {
        let mut n = vec![Vec3::ZERO; self.vertices.len()];

        for (i, face) in self.faces.iter().enumerate() {
            let fnorm = self.triangle(i).normal();
            for &v in face {
                n[v as usize] += fnorm;
            }
        }

        self.normals = n.iter().map(|v| v.normalize_or_zero()).collect();
    }
}

impl Shape for Mesh {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let triangle = |i| self.triangle(i);
        let best = if self.use_bvh {
            self.bvh.hit(&triangle, ray, t_min, t_max, &mut 0)
        } else {
            bvh::nearest(0..self.faces.len(), &triangle, ray, t_min, t_max)
        };

        let BvhHit {
            face,
            t,
            beta,
            gamma,
        } = best?;
        let [i, j, k] = self.faces[face];
        let alpha = 1.0 - beta - gamma;

        let n = if !self.normals.is_empty() {
            (alpha * self.normals[i as usize]
                + beta * self.normals[j as usize]
                + gamma * self.normals[k as usize])
                .normalize()
        } else {
            self.triangle(face).normal()
        };

        // without texture coords every hit gets (0, 0), so only solid-ish textures make sense
        let uv = if !self.uvs.is_empty() {
            alpha * self.uvs[i as usize]
                + beta * self.uvs[j as usize]
                + gamma * self.uvs[k as usize]
        } else {
            Vec2::ZERO
        };

        Some(Hit {
            t,
            p: ray.at(t),
            n,
            uv,
            materialid: self.material,
        })
    }

    fn bvh_visits(&self, ray: &Ray, t_min: f32, t_max: f32) -> u32 {
        let mut visits = 0;
        if self.use_bvh {
            self.bvh
                .hit(&|i| self.triangle(i), ray, t_min, t_max, &mut visits);
        }
        visits
    }

    fn occluded(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        let triangle = |i| self.triangle(i);
        if self.use_bvh {
            self.bvh.occluded(&triangle, ray, t_min, t_max)
        } else {
            (0..self.faces.len()).any(|i| triangle(i).hit(ray, t_min, t_max).is_some())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::test_util::*;

    // a ray straight down -z from above the point (x, y)
    fn ray_down_at(x: f32, y: f32) -> Ray {
        Ray::new(Vec3::new(x, y, 5.0), Vec3::NEG_Z)
    }

    // the unit square in the z = 0 plane split into two triangles along its diagonal,
    // sharing the corners 0 and 2
    fn square() -> Mesh {
        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        Mesh::new(vertices, vec![[0, 1, 2], [0, 2, 3]], TEST_MAT)
    }

    // two triangles folded along a ridge on the y axis, like an open book facing +z
    // the ridge corners 0 and 1 are shared, the left wing 2 and right wing 3 are not
    //
    // left face normal is (-1, 0, 1) / sqrt 2, right face normal is (1, 0, 1) / sqrt 2
    fn folded_vertices() -> Vec<Vec3> {
        vec![
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, -1.0),
        ]
    }

    fn smooth_fold() -> Mesh {
        Mesh::new(folded_vertices(), vec![[0, 1, 2], [0, 3, 1]], TEST_MAT)
    }

    // the same fold with no shared vertices, so nothing is averaged across the ridge
    fn hard_fold() -> Mesh {
        let [p, q, l, r] = folded_vertices().try_into().unwrap();
        Mesh::new(vec![p, q, l, p, r, q], vec![[0, 1, 2], [3, 4, 5]], TEST_MAT)
    }

    fn left_normal() -> Vec3 {
        Vec3::new(-1.0, 0.0, 1.0).normalize()
    }

    fn right_normal() -> Vec3 {
        Vec3::new(1.0, 0.0, 1.0).normalize()
    }

    // deletes the temp obj file when dropped, even if loading it panicked
    struct TempFile(std::path::PathBuf);

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    // writes `src` to a temp file named after the test and loads it
    #[track_caller]
    fn load_obj(name: &str, src: &str) -> Mesh {
        let file = TempFile(std::env::temp_dir().join(format!(
            "renderbender_test_{}_{name}.obj",
            std::process::id()
        )));
        fs::write(&file.0, src).unwrap();
        Mesh::load_obj_from_path(file.0.to_str().unwrap(), TEST_MAT)
    }

    #[track_caller]
    fn assert_vecs(got: &[Vec3], expected: &[Vec3]) {
        assert_eq!(
            got.len(),
            expected.len(),
            "expected {expected:?}, got {got:?}"
        );
        for (g, e) in got.iter().zip(expected) {
            assert!(
                g.abs_diff_eq(*e, EPSILON),
                "expected {expected:?}, got {got:?}"
            );
        }
    }

    // --- constructor ---

    #[test]
    #[should_panic(expected = "out of range")]
    fn new_rejects_out_of_range_index() {
        Mesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            vec![[0, 1, 3]],
            TEST_MAT,
        );
    }

    #[test]
    fn new_computes_vertex_normals() {
        assert_vecs(&square().normals, &[Vec3::Z; 4]);
    }

    #[test]
    fn shared_vertices_average_face_normals() {
        // the ridge corners touch both faces, so their normals average to straight up +z
        // the wing corners touch one face each and keep that face's normal
        assert_vecs(
            &smooth_fold().normals,
            &[Vec3::Z, Vec3::Z, left_normal(), right_normal()],
        );
    }

    #[test]
    fn unshared_vertices_keep_face_normals() {
        let l = left_normal();
        let r = right_normal();
        assert_vecs(&hard_fold().normals, &[l, l, l, r, r, r]);
    }

    #[test]
    fn opposite_faces_on_a_vertex_cancel_to_zero() {
        // two copies of one triangle with opposite windings: the normals sum to 0 and
        // normalize_or_zero keeps that as 0 instead of NaN
        let mesh = Mesh::new(
            vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            vec![[0, 1, 2], [0, 2, 1]],
            TEST_MAT,
        );
        assert_vecs(&mesh.normals, &[Vec3::ZERO; 3]);
    }

    // --- hits ---

    #[test]
    fn head_on_hit_on_flat_mesh() {
        // both triangles of the square report the same flat +z normal
        for (x, y) in [(0.75, 0.25), (0.25, 0.75)] {
            let hit = square()
                .hit(&ray_down_at(x, y), 0.0, 100.0)
                .expect("ray should hit");
            assert_hit(&hit, 5.0, Vec3::new(x, y, 0.0), Vec3::Z);
        }
    }

    #[test]
    fn hit_carries_mesh_material() {
        let hit = square().hit(&ray_down_at(0.5, 0.25), 0.0, 100.0).unwrap();
        assert_eq!(hit.materialid, TEST_MAT);
    }

    #[test]
    fn returns_nearest_face_whatever_the_order() {
        // two stacked triangles at z = -2 and z = 0, listed far first, then near first
        let vertices = vec![
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(1.0, 0.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        for faces in [vec![[0, 1, 2], [3, 4, 5]], vec![[3, 4, 5], [0, 1, 2]]] {
            let mesh = Mesh::new(vertices.clone(), faces, TEST_MAT);
            let hit = mesh.hit(&ray_down_at(0.25, 0.25), 0.0, 100.0).unwrap();
            assert_hit(&hit, 5.0, Vec3::new(0.25, 0.25, 0.0), Vec3::Z);
        }
    }

    #[test]
    fn smooth_normal_is_interpolated() {
        // (-0.5, 0, -0.5) is halfway from the ridge to the left wing: weights are
        // 0.25 on each ridge corner and 0.5 on the wing, so the normal is half +z
        // and half the left face normal, tilted less than the flat face
        let ray = Ray::new(Vec3::new(-0.5, 0.0, 5.0), Vec3::NEG_Z);
        let hit = smooth_fold().hit(&ray, 0.0, 100.0).expect("ray should hit");
        let n = (0.5 * Vec3::Z + 0.5 * left_normal()).normalize();
        assert_hit(&hit, 5.5, Vec3::new(-0.5, 0.0, -0.5), n);
    }

    #[test]
    fn smooth_normal_is_continuous_across_ridge() {
        // on the ridge only the shared corners have weight, so both faces give +z
        let hit = smooth_fold()
            .hit(&ray_down_at(0.0, 0.0), 0.0, 100.0)
            .expect("ray should hit");
        assert_hit(&hit, 5.0, Vec3::ZERO, Vec3::Z);
    }

    #[test]
    fn hard_normal_is_the_face_normal() {
        // the same points on the hard fold get the flat face normals of each side
        let mesh = hard_fold();
        let left = mesh
            .hit(
                &Ray::new(Vec3::new(-0.5, 0.0, 5.0), Vec3::NEG_Z),
                0.0,
                100.0,
            )
            .unwrap();
        assert_hit(&left, 5.5, Vec3::new(-0.5, 0.0, -0.5), left_normal());
        let right = mesh
            .hit(&Ray::new(Vec3::new(0.5, 0.0, 5.0), Vec3::NEG_Z), 0.0, 100.0)
            .unwrap();
        assert_hit(&right, 5.5, Vec3::new(0.5, 0.0, -0.5), right_normal());
    }

    // --- misses ---

    #[test]
    fn ray_beside_mesh_misses() {
        assert!(square().hit(&ray_down_at(1.5, 0.5), 0.0, 100.0).is_none());
    }

    #[test]
    fn empty_mesh_misses() {
        let mesh = Mesh::new(Vec::new(), Vec::new(), TEST_MAT);
        assert!(mesh.hit(&ray_down_at(0.0, 0.0), 0.0, 100.0).is_none());
    }

    #[test]
    fn mesh_behind_ray_is_missed() {
        let ray = Ray::new(Vec3::new(0.5, 0.25, 5.0), Vec3::Z);
        assert!(square().hit(&ray, 0.0, 100.0).is_none());
    }

    // --- t range ---

    #[test]
    fn t_max_before_mesh_misses() {
        assert!(square().hit(&ray_down_at(0.5, 0.25), 0.0, 3.0).is_none());
    }

    #[test]
    fn t_min_skips_near_face() {
        // stacked faces at t = 5 and t = 7, t_min = 6 should skip to the far one
        let vertices = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(1.0, 0.0, -2.0),
            Vec3::new(0.0, 1.0, -2.0),
        ];
        let mesh = Mesh::new(vertices, vec![[0, 1, 2], [3, 4, 5]], TEST_MAT);
        let hit = mesh.hit(&ray_down_at(0.25, 0.25), 6.0, 100.0).unwrap();
        assert_hit(&hit, 7.0, Vec3::new(0.25, 0.25, -2.0), Vec3::Z);
    }

    #[test]
    fn t_min_rejects_ray_starting_on_mesh() {
        let ray = Ray::new(Vec3::new(0.5, 0.25, 0.0), Vec3::new(0.0, 0.6, 0.8));
        assert!(square().hit(&ray, 0.005, 100.0).is_none());
    }

    // --- bvh ---

    #[test]
    fn bvh_matches_testing_every_face() {
        let mut mesh = Mesh::load_obj_from_path("assets/spot_low.obj", TEST_MAT);
        let mut hits = 0;

        for dir in [Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y, Vec3::new(0.3, -0.5, 0.8)] {
            let (u, v) = dir.normalize().any_orthonormal_pair();
            for i in -20..=20 {
                for j in -20..=20 {
                    let offset = (u * i as f32 + v * j as f32) * 0.06;
                    let ray = Ray::new(offset - dir * 5.0, dir);

                    mesh.set_use_bvh(true);
                    let fast = mesh.hit(&ray, 0.0, 100.0).map(|h| h.t);
                    let fast_occluded = mesh.occluded(&ray, 0.0, 100.0);
                    mesh.set_use_bvh(false);
                    let slow = mesh.hit(&ray, 0.0, 100.0).map(|h| h.t);

                    assert_eq!(fast, slow, "{ray}");
                    assert_eq!(fast_occluded, slow.is_some(), "{ray}");
                    assert_eq!(mesh.occluded(&ray, 0.0, 100.0), slow.is_some(), "{ray}");
                    hits += slow.is_some() as u32;
                }
            }
        }
        assert!(hits > 100, "only {hits} rays hit the mesh");
    }

    #[test]
    fn bvh_visits_is_zero_with_bvh_off() {
        let mut mesh = square();
        assert_eq!(mesh.bvh_visits(&ray_down_at(0.5, 0.25), 0.0, 100.0), 1);
        mesh.set_use_bvh(false);
        assert_eq!(mesh.bvh_visits(&ray_down_at(0.5, 0.25), 0.0, 100.0), 0);
    }

    #[test]
    fn transformed_mesh_is_hit_at_its_new_position() {
        let mut mesh = square();
        mesh.transform(Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)));
        assert!(mesh.hit(&ray_down_at(10.5, 0.25), 0.0, 100.0).is_some());
        assert!(mesh.hit(&ray_down_at(0.5, 0.25), 0.0, 100.0).is_none());
    }

    #[test]
    fn occluded_respects_t_range() {
        let mut mesh = square();
        for on in [true, false] {
            mesh.set_use_bvh(on);
            assert!(mesh.occluded(&ray_down_at(0.5, 0.25), 0.0, 100.0));
            assert!(!mesh.occluded(&ray_down_at(0.5, 0.25), 0.0, 3.0));
            assert!(!mesh.occluded(&ray_down_at(0.5, 0.25), 6.0, 100.0));
        }
    }

    // --- obj loading ---

    #[test]
    fn obj_loads_positions_faces_and_normals() {
        // the file's normal is deliberately not the face normal, and not unit length,
        // so this checks it's read from the file and normalized rather than computed
        let mesh = load_obj(
            "basic",
            "v 0 0 0\n\
             v 1 0 0\n\
             v 0 1 0\n\
             vn 0 2 2\n\
             f 1//1 2//1 3//1\n",
        );
        assert_vecs(&mesh.vertices, &[Vec3::ZERO, Vec3::X, Vec3::Y]);
        assert_eq!(mesh.faces, vec![[0, 1, 2]]);
        assert_vecs(&mesh.normals, &[Vec3::new(0.0, 1.0, 1.0).normalize(); 3]);
        assert_eq!(mesh.material, TEST_MAT);
    }

    #[test]
    fn obj_reuses_repeated_corners() {
        // a square as two triangles: corners 1 and 3 appear in both faces with the same
        // v//vn pair, so they become one vertex each and the mesh has 4, not 6
        let mesh = load_obj(
            "shared",
            "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\n\
             vn 0 0 1\n\
             f 1//1 2//1 3//1\n\
             f 1//1 3//1 4//1\n",
        );
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.faces, vec![[0, 1, 2], [0, 2, 3]]);
    }

    #[test]
    fn obj_splits_corner_with_different_normals() {
        // the same two positions used with two different normals: each (v, vn) pair
        // is its own vertex, which is how a hard edge is stored
        let mesh = load_obj(
            "split",
            "v 0 -1 0\nv 0 1 0\nv -1 0 -1\nv 1 0 -1\n\
             vn -1 0 1\nvn 1 0 1\n\
             f 1//1 2//1 3//1\n\
             f 1//2 4//2 2//2\n",
        );
        assert_eq!(mesh.vertices.len(), 6);
        assert_eq!(mesh.faces, vec![[0, 1, 2], [3, 4, 5]]);
        assert_vecs(&mesh.vertices[3..4], &[Vec3::new(0.0, -1.0, 0.0)]);
        let l = left_normal();
        let r = right_normal();
        assert_vecs(&mesh.normals, &[l, l, l, r, r, r]);
    }

    #[test]
    fn obj_without_normals_computes_them() {
        // the fold with plain `f v v v` faces shares the ridge, so it comes out smooth
        let mesh = load_obj(
            "no_normals",
            "v 0 -1 0\nv 0 1 0\nv -1 0 -1\nv 1 0 -1\n\
             f 1 2 3\n\
             f 1 4 2\n",
        );
        assert_vecs(
            &mesh.normals,
            &[Vec3::Z, Vec3::Z, left_normal(), right_normal()],
        );
    }

    #[test]
    fn obj_reads_texture_coordinates() {
        // v/vt/vn corners keep their uvs, and the same position with two uvs is two vertices
        let mesh = load_obj(
            "uvs",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\n\
             vt 0 0\nvt 1 0\nvt 0 1\nvt 0.5 0.5\n\
             vn 0 0 1\n\
             f 1/1/1 2/2/1 3/3/1\n\
             f 1/4/1 2/2/1 3/3/1\n",
        );
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(
            mesh.uvs,
            vec![Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::new(0.5, 0.5)]
        );
    }

    #[test]
    fn obj_without_texture_coordinates_has_no_uvs() {
        let mesh = load_obj("no_uvs", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
        assert!(mesh.uvs.is_empty());
    }

    #[test]
    fn hit_interpolates_vertex_uvs() {
        // uvs are the corner positions scaled by 2, so the hit at (0.25, 0.5) has uv (0.5, 1.0)
        let mesh = load_obj(
            "hit_uvs",
            "v 0 0 0\nv 1 0 0\nv 0 1 0\n\
             vt 0 0\nvt 2 0\nvt 0 2\n\
             f 1/1 2/2 3/3\n",
        );
        let hit = mesh.hit(&ray_down_at(0.25, 0.5), 0.0, 100.0).unwrap();
        assert!(
            hit.uv.abs_diff_eq(Vec2::new(0.5, 1.0), EPSILON),
            "uv: got {}",
            hit.uv
        );
    }

    #[test]
    fn hit_without_uvs_is_zero() {
        let hit = square().hit(&ray_down_at(0.5, 0.25), 0.0, 100.0).unwrap();
        assert_eq!(hit.uv, Vec2::ZERO);
    }

    #[test]
    fn obj_ignores_comments_and_unsupported_lines() {
        let mesh = load_obj(
            "ignored",
            "# a comment\n\
             mtllib thing.mtl\n\
             o thing\n\
             g group\n\
             s 1\n\
             usemtl stuff\n\
             \n\
             v 0 0 0\nv 1 0 0\nv 0 1 0\n\
             f 1 2 3\n",
        );
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.faces.len(), 1);
    }

    #[test]
    fn loaded_obj_can_be_hit() {
        let mesh = load_obj("hit", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
        let hit = mesh.hit(&ray_down_at(0.25, 0.25), 0.0, 100.0).unwrap();
        assert_hit(&hit, 5.0, Vec3::new(0.25, 0.25, 0.0), Vec3::Z);
    }

    #[test]
    #[should_panic(expected = "only triangular faces are supported")]
    fn obj_rejects_quads() {
        load_obj("quad", "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n");
    }

    #[test]
    #[should_panic(expected = "failed to read obj file")]
    fn obj_missing_file_panics() {
        Mesh::load_obj_from_path("this/file/does/not/exist.obj", TEST_MAT);
    }
}
