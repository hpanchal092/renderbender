use glam::Vec3;

use crate::{ray::Ray, shapes::triangle::Triangle};

const LEAF_SIZE: usize = 4;

// keeps boxes around axis-aligned faces from having zero thickness
const PADDING: f32 = 1e-4;

#[derive(Clone, Copy)]
pub struct Aabb {
    min: Vec3,
    max: Vec3,
}

impl Aabb {
    fn around(points: impl Iterator<Item = Vec3>) -> Aabb {
        let mut min = Vec3::INFINITY;
        let mut max = Vec3::NEG_INFINITY;
        for p in points {
            min = min.min(p);
            max = max.max(p);
        }
        Aabb {
            min: min - PADDING,
            max: max + PADDING,
        }
    }

    fn longest_axis(&self) -> usize {
        let size = self.max - self.min;
        if size.x >= size.y && size.x >= size.z {
            0
        } else if size.y >= size.z {
            1
        } else {
            2
        }
    }

    // the t where the ray enters the box, or t_min if it starts inside
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<f32> {
        let t0 = (self.min - ray.origin()) * ray.inv_direction();
        let t1 = (self.max - ray.origin()) * ray.inv_direction();
        let enter = t0.min(t1).max_element().max(t_min);
        let exit = t0.max(t1).min_element().min(t_max);

        (enter <= exit).then_some(enter)
    }
}

pub struct BvhHit {
    pub face: usize,
    pub t: f32,
    pub beta: f32,
    pub gamma: f32,
}

pub enum Node {
    Leaf {
        bounds: Aabb,
        first: usize,
        count: usize,
    },
    Interior {
        bounds: Aabb,
        left: Box<Node>,
        right: Box<Node>,
    },
}

impl Node {
    // reorders faces so that each leaf is a contiguous run
    pub fn build(vertices: &[Vec3], faces: &mut [[u32; 3]]) -> Node {
        Node::build_from(vertices, faces, 0)
    }

    fn build_from(vertices: &[Vec3], faces: &mut [[u32; 3]], first: usize) -> Node {
        let bounds = Aabb::around(faces.iter().flatten().map(|&v| vertices[v as usize]));

        if faces.len() <= LEAF_SIZE {
            return Node::Leaf {
                bounds,
                first,
                count: faces.len(),
            };
        }

        let axis = bounds.longest_axis();
        // sum of the corners, sorts the same as the centroid
        let key =
            |face: &[u32; 3]| -> f32 { face.iter().map(|&v| vertices[v as usize][axis]).sum() };

        let mid = faces.len() / 2;
        faces.select_nth_unstable_by(mid, |a, b| key(a).total_cmp(&key(b)));
        let (l, r) = faces.split_at_mut(mid);

        Node::Interior {
            bounds,
            left: Box::new(Node::build_from(vertices, l, first)),
            right: Box::new(Node::build_from(vertices, r, first + mid)),
        }
    }

    fn bounds(&self) -> &Aabb {
        match self {
            Node::Leaf { bounds, .. } | Node::Interior { bounds, .. } => bounds,
        }
    }

    // adds the number of nodes whose box the ray was tested against to visits
    pub fn hit(
        &self,
        triangle: &impl Fn(usize) -> Triangle,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
        visits: &mut u32,
    ) -> Option<BvhHit> {
        *visits += 1;
        self.bounds().hit(ray, t_min, t_max)?;
        self.hit_inside(triangle, ray, t_min, t_max, visits)
    }

    // assumes the ray already hit this node's box
    fn hit_inside(
        &self,
        triangle: &impl Fn(usize) -> Triangle,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
        visits: &mut u32,
    ) -> Option<BvhHit> {
        match self {
            Node::Leaf { first, count, .. } => {
                nearest(*first..*first + *count, triangle, ray, t_min, t_max)
            }
            Node::Interior { left, right, .. } => {
                *visits += 2;
                let t_left = left.bounds().hit(ray, t_min, t_max);
                let t_right = right.bounds().hit(ray, t_min, t_max);

                let (near, far, t_far) = match (t_left, t_right) {
                    (None, None) => return None,
                    (Some(_), None) => return left.hit_inside(triangle, ray, t_min, t_max, visits),
                    (None, Some(_)) => {
                        return right.hit_inside(triangle, ray, t_min, t_max, visits);
                    }
                    (Some(l), Some(r)) if l <= r => (left, right, r),
                    (Some(l), Some(_)) => (right, left, l),
                };

                match near.hit_inside(triangle, ray, t_min, t_max, visits) {
                    None => far.hit_inside(triangle, ray, t_min, t_max, visits),
                    Some(hit) if hit.t < t_far => Some(hit),
                    // the boxes can overlap, so the far one may still have something closer
                    Some(hit) => far
                        .hit_inside(triangle, ray, t_min, hit.t, visits)
                        .or(Some(hit)),
                }
            }
        }
    }

    pub fn occluded(
        &self,
        triangle: &impl Fn(usize) -> Triangle,
        ray: &Ray,
        t_min: f32,
        t_max: f32,
    ) -> bool {
        if self.bounds().hit(ray, t_min, t_max).is_none() {
            return false;
        }
        match self {
            Node::Leaf { first, count, .. } => {
                (*first..*first + *count).any(|i| triangle(i).hit(ray, t_min, t_max).is_some())
            }
            Node::Interior { left, right, .. } => {
                left.occluded(triangle, ray, t_min, t_max)
                    || right.occluded(triangle, ray, t_min, t_max)
            }
        }
    }
}

// tests every face in the range
pub fn nearest(
    faces: std::ops::Range<usize>,
    triangle: &impl Fn(usize) -> Triangle,
    ray: &Ray,
    t_min: f32,
    t_max: f32,
) -> Option<BvhHit> {
    let mut closest_t = t_max;
    let mut best = None;

    for face in faces {
        if let Some((t, beta, gamma)) = triangle(face).hit(ray, t_min, closest_t) {
            closest_t = t;
            best = Some(BvhHit {
                face,
                t,
                beta,
                gamma,
            });
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_box() -> Aabb {
        Aabb::around([Vec3::ZERO, Vec3::ONE].into_iter())
    }

    // n triangles in a row along x
    fn strip(n: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let mut vertices = Vec::new();
        for i in 0..n {
            // visits 0..n out of order when n isn't a multiple of 7
            let x = (i * 7 % n) as f32;
            vertices.extend([
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(x + 1.0, 0.0, 0.0),
                Vec3::new(x, 1.0, 0.0),
            ]);
        }
        let faces = (0..n).map(|i| [3 * i, 3 * i + 1, 3 * i + 2]).collect();
        (vertices, faces)
    }

    // checks the boxes on the way down and returns the (first, count) of every leaf
    fn check_leaves(node: &Node, vertices: &[Vec3], faces: &[[u32; 3]]) -> Vec<(usize, usize)> {
        let runs = match node {
            Node::Leaf { first, count, .. } => vec![(*first, *count)],
            Node::Interior { left, right, .. } => {
                let mut runs = check_leaves(left, vertices, faces);
                runs.extend(check_leaves(right, vertices, faces));
                runs
            }
        };
        let b = node.bounds();
        for &(first, count) in &runs {
            for &v in faces[first..first + count].iter().flatten() {
                let p = vertices[v as usize];
                assert!(p.cmpge(b.min).all() && p.cmple(b.max).all());
            }
        }
        runs
    }

    // --- boxes ---

    #[test]
    fn ray_hits_box_at_entry() {
        let ray = Ray::new(Vec3::new(0.5, 0.5, 5.0), Vec3::NEG_Z);
        let t = unit_box().hit(&ray, 0.0, 100.0).expect("ray should hit");
        assert!((t - 4.0).abs() < 1e-3, "got {t}");
    }

    #[test]
    fn ray_beside_box_misses() {
        let ray = Ray::new(Vec3::new(1.5, 0.5, 5.0), Vec3::NEG_Z);
        assert!(unit_box().hit(&ray, 0.0, 100.0).is_none());
    }

    #[test]
    fn diagonal_ray_hits_box_from_either_side() {
        for side in [-1.0, 1.0] {
            let ray = Ray::new(Vec3::splat(0.5 + side * 3.0), Vec3::splat(-side));
            assert!(unit_box().hit(&ray, 0.0, 100.0).is_some());
        }
    }

    #[test]
    fn box_outside_t_range_misses() {
        let ray = Ray::new(Vec3::new(0.5, 0.5, 5.0), Vec3::NEG_Z);
        assert!(unit_box().hit(&ray, 0.0, 3.0).is_none());
        assert!(unit_box().hit(&ray, 6.0, 100.0).is_none());
    }

    #[test]
    fn ray_starting_inside_box_enters_at_t_min() {
        let ray = Ray::new(Vec3::splat(0.5), Vec3::X);
        assert_eq!(unit_box().hit(&ray, 0.005, 100.0), Some(0.005));
    }

    #[test]
    fn flat_box_is_hit() {
        let flat = Aabb::around([Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0)].into_iter());
        let down = Ray::new(Vec3::new(0.3, 2.0, 0.6), Vec3::new(0.1, -1.0, 0.1));
        assert!(flat.hit(&down, 0.0, 100.0).is_some());
        // sliding along inside the plane
        let along = Ray::new(Vec3::new(-1.0, 0.0, 0.5), Vec3::X);
        assert!(flat.hit(&along, 0.0, 100.0).is_some());
    }

    // --- visit counts ---

    fn count_visits(ray: &Ray, faces: u32) -> u32 {
        let (vertices, mut faces) = strip(faces);
        let root = Node::build(&vertices, &mut faces);
        let triangle = |i: usize| {
            let [a, b, c] = faces[i].map(|v| vertices[v as usize]);
            Triangle::new(a, b, c)
        };
        let mut visits = 0;
        root.hit(&triangle, ray, 0.0, 100.0, &mut visits);
        visits
    }

    #[test]
    fn missing_the_root_is_one_visit() {
        let ray = Ray::new(Vec3::new(0.5, 5.0, 5.0), Vec3::NEG_Z);
        assert_eq!(count_visits(&ray, 100), 1);
    }

    #[test]
    fn single_leaf_is_one_visit() {
        let ray = Ray::new(Vec3::new(0.25, 0.25, 5.0), Vec3::NEG_Z);
        assert_eq!(count_visits(&ray, 4), 1);
    }

    #[test]
    fn each_level_visits_both_children() {
        // 8 faces make a root and two leaves, 16 add one more level
        let ray = Ray::new(Vec3::new(0.25, 0.25, 5.0), Vec3::NEG_Z);
        assert_eq!(count_visits(&ray, 8), 3);
        assert_eq!(count_visits(&ray, 16), 5);
    }

    // --- building ---

    #[test]
    fn leaves_cover_every_face_once() {
        for n in [1, 4, 5, 9, 100] {
            let (vertices, mut faces) = strip(n);
            let original = faces.clone();
            let root = Node::build(&vertices, &mut faces);

            let mut next = 0;
            for (first, count) in check_leaves(&root, &vertices, &faces) {
                assert_eq!(first, next);
                assert!(count <= LEAF_SIZE);
                next += count;
            }
            assert_eq!(next, n as usize);

            faces.sort();
            assert_eq!(faces, original);
        }
    }

    #[test]
    fn identical_faces_still_split() {
        let vertices = [Vec3::ZERO, Vec3::X, Vec3::Y];
        let mut faces = vec![[0, 1, 2]; 50];
        let root = Node::build(&vertices, &mut faces);
        let runs = check_leaves(&root, &vertices, &faces);
        assert_eq!(runs.iter().map(|(_, count)| count).sum::<usize>(), 50);
    }
}
