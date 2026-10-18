use crate::ray::Ray;
use glam::Vec3;

pub struct Camera {
    origin: Vec3, // position
    u: Vec3,      // right vector
    v: Vec3,      // up vector
    w: Vec3,      // backwards vector

    lower_left: Vec3, // world-space position of the lower left corner of the viewport
    viewport_u: Vec3, // viewport horizontal edge
    viewport_v: Vec3, // viewport vertical edge
}

impl Camera {
    /*
     * eye: the position,
     * target: where it's looking at
     * up: just a 0, 1, 0 vector, true up hint
     * vfov_deg: VERTICAL field of view in DEGREES, small is more zoom, big is less zoom
     * aspect: the aspect ratio as a float, ex. 16.0 / 9.0, 4.0 / 3.0
     */
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32) -> Self {
        let theta = vfov_deg.to_radians(); // convert to radians

        // viewport is the 2d rectangle that all of the 3d stuff gets collapsed onto
        let viewport_h = 2.0 * (theta * 0.5).tan(); // calculate the height w math
        let viewport_w = aspect * viewport_h; // multiply height w the aspect ratio to get width

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u); // no need to normalize since its already noramlized

        // make edge vectors of the viewport
        let viewport_u = u * viewport_w; // horizontal edge
        let viewport_v = v * viewport_h; // vertical edge

        let lower_left = eye // start at the eye
            - w // move 1 unit forward, towards where camera is facing
            - viewport_u / 2.0 // go left half the width of the viewport
            - viewport_v / 2.0; // go down half the height of the viewport

        Self {
            origin: eye,
            u,
            v,
            w,
            lower_left,
            viewport_u,
            viewport_v,
        }
    }

    // unit vector pointing to the right of the image
    pub fn right(&self) -> Vec3 {
        self.u
    }

    // unit vector pointing to the top of the image
    pub fn up(&self) -> Vec3 {
        self.v
    }

    // unit vector the camera looks along, from the eye towards the target
    pub fn forward(&self) -> Vec3 {
        -self.w
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        // point on the viewport this pixel looks through
        let p = self.lower_left + (s * self.viewport_u) + (t * self.viewport_v);
        // perspective: every ray leaves the eye
        // normalized so that t along a camera ray is a distance, which the scene's t range relies on
        Ray::new(self.origin, (p - self.origin).normalize())
    }
}

// yeah im ngl i just used claude to make all of these
#[cfg(test)]
mod tests {
    use super::*;
    const EPSILON: f32 = 1e-5;

    // compare a ray against an expected origin and (not necessarily normalized) direction
    // the camera hands out unit directions, so this also checks the ray is normalized
    #[track_caller]
    fn assert_ray(ray: &Ray, origin: Vec3, dir: Vec3) {
        let expected_dir = dir.normalize();
        assert!(
            ray.origin().abs_diff_eq(origin, EPSILON),
            "origin: expected {origin}, got {}",
            ray.origin()
        );
        assert!(
            ray.direction().abs_diff_eq(expected_dir, EPSILON),
            "direction: expected {expected_dir}, got {}",
            ray.direction()
        );
    }

    /*
     * eye at origin looking down -z, vfov 90, aspect 2
     * viewport height = 2 * tan(45) = 2, width = 2 * 2 = 4, 1 unit in front of the eye
     * so the viewplane spans x in [-2, 2], y in [-1, 1] at z = -1
     */
    fn simple_camera(eye: Vec3) -> Camera {
        Camera::new(eye, eye + Vec3::NEG_Z, Vec3::Y, 90.0, 2.0)
    }

    #[test]
    fn corner_rays_at_origin() {
        let cam = simple_camera(Vec3::ZERO);

        assert_ray(&cam.ray(0.0, 0.0), Vec3::ZERO, Vec3::new(-2.0, -1.0, -1.0)); // lower left
        assert_ray(&cam.ray(1.0, 0.0), Vec3::ZERO, Vec3::new(2.0, -1.0, -1.0)); // lower right
        assert_ray(&cam.ray(0.0, 1.0), Vec3::ZERO, Vec3::new(-2.0, 1.0, -1.0)); // upper left
        assert_ray(&cam.ray(1.0, 1.0), Vec3::ZERO, Vec3::new(2.0, 1.0, -1.0)); // upper right
    }

    #[test]
    fn center_ray_at_origin() {
        let cam = simple_camera(Vec3::ZERO);
        assert_ray(&cam.ray(0.5, 0.5), Vec3::ZERO, Vec3::NEG_Z);
    }

    #[test]
    fn interior_point_on_viewplane() {
        // s = 0.25 -> x = -2 + 0.25 * 4 = -1, t = 0.75 -> y = -1 + 0.75 * 2 = 0.5
        let cam = simple_camera(Vec3::ZERO);
        assert_ray(&cam.ray(0.25, 0.75), Vec3::ZERO, Vec3::new(-1.0, 0.5, -1.0));
    }

    #[test]
    fn corner_rays_with_moved_eye() {
        // moving the camera without rotating it should move the origins but keep the directions
        let eye = Vec3::new(1.0, 2.0, 3.0);
        let cam = simple_camera(eye);

        assert_ray(&cam.ray(0.0, 0.0), eye, Vec3::new(-2.0, -1.0, -1.0));
        assert_ray(&cam.ray(1.0, 0.0), eye, Vec3::new(2.0, -1.0, -1.0));
        assert_ray(&cam.ray(0.0, 1.0), eye, Vec3::new(-2.0, 1.0, -1.0));
        assert_ray(&cam.ray(1.0, 1.0), eye, Vec3::new(2.0, 1.0, -1.0));
        assert_ray(&cam.ray(0.5, 0.5), eye, Vec3::NEG_Z);
    }

    #[test]
    fn corner_rays_looking_down_positive_x() {
        /*
         * looking down +x with +y up means right is +z
         * vfov 90, aspect 1 -> viewplane is 2x2, 1 unit away at x = 1
         * so the corners are at x = 1, y in [-1, 1], z in [-1, 1]
         */
        let cam = Camera::new(Vec3::ZERO, Vec3::X, Vec3::Y, 90.0, 1.0);

        assert_ray(&cam.ray(0.0, 0.0), Vec3::ZERO, Vec3::new(1.0, -1.0, -1.0));
        assert_ray(&cam.ray(1.0, 0.0), Vec3::ZERO, Vec3::new(1.0, -1.0, 1.0));
        assert_ray(&cam.ray(0.0, 1.0), Vec3::ZERO, Vec3::new(1.0, 1.0, -1.0));
        assert_ray(&cam.ray(1.0, 1.0), Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
        assert_ray(&cam.ray(0.5, 0.5), Vec3::ZERO, Vec3::X);
    }

    #[test]
    fn center_ray_points_at_target() {
        let eye = Vec3::new(3.0, 4.0, 5.0);
        let target = Vec3::new(-1.0, 0.0, 2.0);
        let cam = Camera::new(eye, target, Vec3::Y, 60.0, 16.0 / 9.0);

        assert_ray(&cam.ray(0.5, 0.5), eye, target - eye);
    }

    #[test]
    fn field_of_view_angles() {
        let vfov: f32 = 60.0;
        let aspect: f32 = 4.0 / 3.0;
        let cam = Camera::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, vfov, aspect);

        // top-center to bottom-center should span the vertical fov
        let top = cam.ray(0.5, 1.0).direction();
        let bottom = cam.ray(0.5, 0.0).direction();
        assert!((top.angle_between(bottom) - vfov.to_radians()).abs() < EPSILON);

        // left-center to right-center: tan(hfov / 2) = aspect * tan(vfov / 2)
        let hfov = 2.0 * (aspect * (vfov.to_radians() * 0.5).tan()).atan();
        let left = cam.ray(0.0, 0.5).direction();
        let right = cam.ray(1.0, 0.5).direction();
        assert!((left.angle_between(right) - hfov).abs() < EPSILON);
    }

    #[test]
    fn basis_is_orthonormal_and_right_handed() {
        let cam = Camera::new(
            Vec3::new(3.0, 4.0, 5.0),
            Vec3::new(-1.0, 0.0, 2.0),
            Vec3::Y,
            45.0,
            1.5,
        );

        assert!((cam.u.length() - 1.0).abs() < EPSILON);
        assert!((cam.v.length() - 1.0).abs() < EPSILON);
        assert!((cam.w.length() - 1.0).abs() < EPSILON);

        assert!(cam.u.dot(cam.v).abs() < EPSILON);
        assert!(cam.v.dot(cam.w).abs() < EPSILON);
        assert!(cam.w.dot(cam.u).abs() < EPSILON);

        assert!(cam.u.cross(cam.v).abs_diff_eq(cam.w, EPSILON));
    }

    #[test]
    fn basis_accessors_match_view() {
        // looking down -z with +y up: right is +x, up is +y, forward is -z
        let cam = simple_camera(Vec3::new(1.0, 2.0, 3.0));
        assert!(cam.right().abs_diff_eq(Vec3::X, EPSILON));
        assert!(cam.up().abs_diff_eq(Vec3::Y, EPSILON));
        assert!(cam.forward().abs_diff_eq(Vec3::NEG_Z, EPSILON));

        // forward always points from the eye at the target, and matches the center ray
        let eye = Vec3::new(3.0, 4.0, 5.0);
        let target = Vec3::new(-1.0, 0.0, 2.0);
        let cam = Camera::new(eye, target, Vec3::Y, 60.0, 16.0 / 9.0);
        assert!(
            cam.forward()
                .abs_diff_eq((target - eye).normalize(), EPSILON)
        );
        assert!(
            cam.forward()
                .abs_diff_eq(cam.ray(0.5, 0.5).direction(), EPSILON)
        );
    }
}
