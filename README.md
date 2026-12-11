# renderbender

A ray tracer written in Rust. This project speeds up triangle mesh rendering with two techniques: a **bounding volume hierarchy (BVH)** and **multithreading**.

By Harsh Panchal and Conner Hsieh for CS 116A.

- **Video:** TODO: add link
- **Poster:** TODO: add link

## Getting started

You need a recent stable version of [Rust](https://rustup.rs) (tested with 1.100).

```sh
git clone https://github.com/hpanchal092/renderbender.git
cd renderbender
cargo run --release --features multithreading --example bunny -- --size 1280x800
```

Run every command from the root of the repository. Images are saved to `pics/`, and each example prints where it wrote them.

## Running the examples

```sh
cargo run --release --example <name>
```

| Example | Scene |
|---|---|
| `bunny` | Stanford bunny, 69,451 triangles |
| `dragon` | Stanford dragon, 871,414 triangles |
| `drill` | Stanford drill bit, 1,288 triangles |
| `vase` | Vase on a pedestal, seen from three cameras |
| `spot` | Spot the cow |
| `pyramid` | Hard-shaded and smooth-shaded pyramids |
| `triangle` | A single triangle with a color at each vertex |
| `earth_texture` | Textured earth and stars |
| `stage1`, `stage2` | Early spheres, planes, shading and shadows |

### Features

Features are chosen at compile time with `--features`. The BVH is on by default and multithreading is off.

| Feature | Effect |
|---|---|
| `multithreading` | Renders on all CPU threads |
| `no-bvh` | Turns the BVH off, so every ray tests every triangle |
| `heatmap` | Colors each pixel by how many BVH nodes its camera ray visited, from blue (few) to red (many) |

```sh
# bvh only
cargo run --release --example drill

# bvh and multithreading
cargo run --release --features multithreading --example drill

# multithreading only
cargo run --release --features multithreading,no-bvh --example drill

# neither
cargo run --release --features no-bvh --example drill

# heat map
cargo run --release --features multithreading,heatmap --example drill
```

`heatmap` and `no-bvh` can't be used together. Only use `heatmap` with scenes that have a mesh: `bunny`, `dragon`, `drill`, `vase`, `spot` and `pyramid`.

To set the number of threads, use `RAYON_NUM_THREADS`:

```sh
RAYON_NUM_THREADS=4 cargo run --release --features multithreading --example bunny
```

### Options for bunny, dragon and drill

These three render a small 64x40 image by default. Options go after `--`:

| Option | Effect |
|---|---|
| `--size WIDTHxHEIGHT` | Image size |
| `--repeat COUNT` | Renders several times and prints the mean time |

```sh
cargo run --release --features multithreading --example dragon -- --size 1280x800 --repeat 5
```

With the BVH off, keep the dragon at its default size. Even that takes about a minute on 16 threads.

## Running the tests

```sh
cargo test
```

## Running the benchmarks

The benchmark script needs Python 3 and runs on Linux or macOS.

```sh
python3 benchmarks/run.py            # both benchmarks, about 15-20 minutes
python3 benchmarks/run.py threads    # 1, 2, 4 and 8 threads with the bvh on
python3 benchmarks/run.py combos     # every combination of bvh and multithreading on the drill
```

Results are saved to `benchmarks/thread_scaling.csv` and `benchmarks/bvh_vs_threads.csv`, replacing any from the last run. For a quick test that keeps the old results:

```sh
python3 benchmarks/run.py --size 160x100 --runs 3 --no-bvh-runs 1 --out /tmp/bench
```

`--help` lists the other options.

## How it works

### Lectures

| Lecture | What we used |
|---|---|
| Lecture 11: Meshes | Vertex and face tables, OBJ loading, vertex normals |
| Lecture 12: Mesh Rendering | Ray-triangle intersection and smooth shading |
| Lecture 15: Accelerating Ray Tracing I | BVH, median split, slab test, shadow ray query |
| Lecture 16: Accelerating Ray Tracing II | Multithreading with Rayon |

### BVH

Each mesh stores its triangles in a binary tree of bounding boxes. If a ray misses a box, it skips every triangle inside. The tree is built by splitting the triangles at the median along the longest axis of their box, until four or fewer are left.

| File | What it does |
|---|---|
| [`src/shapes/bvh.rs`](src/shapes/bvh.rs) | The BVH itself: building the tree (`build_from`), the ray-box slab test (`Aabb::hit`), nearest hit (`hit_inside`) and shadow rays (`occluded`) |
| [`src/shapes/mesh.rs`](src/shapes/mesh.rs) | Builds a BVH for each mesh, and switches it off for `no-bvh` |
| [`src/ray.rs`](src/ray.rs) | Stores the inverse ray direction used by the slab test |
| [`src/scene.rs`](src/scene.rs), [`src/shapes.rs`](src/shapes.rs) | Shadow ray and heat map queries for the whole scene |

### Multithreading

Every pixel can be computed independently, so [Rayon](https://github.com/rayon-rs/rayon) splits the pixels across threads.

| File | What it does |
|---|---|
| [`src/render.rs`](src/render.rs) | The parallel loop over pixels (`trace_pixels`) and the heat map (`render_heatmap`) |
| [`src/shapes.rs`](src/shapes.rs) | Requires every `Shape` to be safe to share between threads |
| [`Cargo.toml`](Cargo.toml) | The `multithreading` feature |

## Results

Both benchmarks used:

- **Image:** 1280x800, 1 sample per pixel, 3 lights
- **Hardware:** Intel Core i7-1260P (12 cores, 16 threads), 16 GB of RAM, Fedora Linux
- **Runs:** the mean of 10 renders with the BVH on, or 3 with it off. Model loading and BVH building are not included.

### BVH and multithreading

Drill scene, 1,288 triangles ([data](benchmarks/drill_bvh_vs_threads.csv)):

| | 1 thread | 16 threads |
|---|---|---|
| **No BVH** | 250.9 s | 19.4 s |
| **BVH** | 0.433 s | 0.073 s |

The BVH alone is 579x faster, 16 threads alone are 12.9x faster, and both together are 3,451x faster.

### Thread scaling

BVH on ([data](benchmarks/thread_scaling.csv)):

| Scene | Triangles | 1 thread | 2 threads | 4 threads | 8 threads | Speedup at 8 |
|---|---|---|---|---|---|---|
| Drill | 1,288 | 0.767 s | 0.380 s | 0.199 s | 0.137 s | 5.6x |
| Bunny | 69,451 | 2.927 s | 1.535 s | 0.899 s | 0.506 s | 5.8x |
| Dragon | 871,414 | 5.007 s | 2.755 s | 1.556 s | 0.957 s | 5.2x |

The two benchmarks were run at different times, so compare times within a table rather than between them.

[`profiles/`](profiles) has flame graphs of the bunny and dragon with each technique on and off.

## Images

TODO: add the hero image, before-and-after pair, and bug image

## Who built what

- **Harsh Panchal:** base ray tracer, mesh support, textures, BVH, heat map, drill scene, benchmark script
- **Conner Hsieh:** multithreading, flame graphs, bunny and dragon scenes, drill model

## Credits

- **Bunny, dragon and drill bit:** [Stanford 3D Scanning Repository](http://graphics.stanford.edu/data/3Dscanrep/)
- **Spot the cow:** [Keenan Crane](https://www.cs.cmu.edu/~kmcrane/Projects/ModelRepository/), CC0
- **Vase, pedestal and backdrop:** modeled in Blender for this project
- **Earth texture** (`assets/earth-map.jpg`): TODO: add source

## References

1. Kay, T. L., & Kajiya, J. T. (1986). Ray tracing complex scenes. *ACM SIGGRAPH Computer Graphics, 20*(4), 269-278. https://doi.org/10.1145/15886.15916
2. Meister, D., Ogaki, S., Benthin, C., Doyle, M. J., Guthe, M., & Bittner, J. (2021). A survey on bounding volume hierarchies for ray tracing. *Computer Graphics Forum, 40*(2), 683-712. https://doi.org/10.1111/cgf.142662
3. Parker, S., Martin, W., Sloan, P.-P. J., Shirley, P., Smits, B., & Hansen, C. (1999). Interactive ray tracing. *Proceedings of the 1999 Symposium on Interactive 3D Graphics*, 119-126. https://doi.org/10.1145/300523.300537
