// Path: crates/textureportal_core/src/gpu/scharr_shader.rs
// Description: WGSL Scharr shader source.

pub const WORKGROUP_SIZE: u32 = 16;

pub const SCHARR_SHADER: &str = r#"
struct Params {
  width: u32,
  height: u32,
}

@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> dx: array<f32>;
@group(0) @binding(2) var<storage, read_write> dy: array<f32>;
@group(0) @binding(3) var<uniform> params: Params;

fn wrap(coord: i32, max: i32) -> i32 {
  var v = coord % max;
  if (v < 0) {
    v = v + max;
  }
  return v;
}

@compute @workgroup_size(16, 16, 1)
fn scharr(@builtin(global_invocation_id) gid: vec3<u32>) {
  let x = gid.x;
  let y = gid.y;
  if (x >= params.width || y >= params.height) {
    return;
  }
  let w = i32(params.width);
  let h = i32(params.height);
  let x0 = wrap(i32(x) - 1, w);
  let x1 = wrap(i32(x), w);
  let x2 = wrap(i32(x) + 1, w);
  let y0 = wrap(i32(y) - 1, h);
  let y1 = wrap(i32(y), h);
  let y2 = wrap(i32(y) + 1, h);

  let s00 = input[u32(x0) + u32(y0) * params.width];
  let s10 = input[u32(x1) + u32(y0) * params.width];
  let s20 = input[u32(x2) + u32(y0) * params.width];
  let s01 = input[u32(x0) + u32(y1) * params.width];
  let s11 = input[u32(x1) + u32(y1) * params.width];
  let s21 = input[u32(x2) + u32(y1) * params.width];
  let s02 = input[u32(x0) + u32(y2) * params.width];
  let s12 = input[u32(x1) + u32(y2) * params.width];
  let s22 = input[u32(x2) + u32(y2) * params.width];

  let gx = (-3.0 * s00) + (0.0 * s10) + (3.0 * s20)
         + (-10.0 * s01) + (0.0 * s11) + (10.0 * s21)
         + (-3.0 * s02) + (0.0 * s12) + (3.0 * s22);

  let gy = (-3.0 * s00) + (-10.0 * s10) + (-3.0 * s20)
         + (0.0 * s01) + (0.0 * s11) + (0.0 * s21)
         + (3.0 * s02) + (10.0 * s12) + (3.0 * s22);

  let scale = 1.0 / 16.0;
  dx[y * params.width + x] = gx * scale;
  dy[y * params.width + x] = gy * scale;
}
"#;
