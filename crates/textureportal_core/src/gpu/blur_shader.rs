// Path: crates/textureportal_core/src/gpu/blur_shader.rs
// Description: WGSL blur shader source.

pub const WORKGROUP_SIZE: u32 = 16;

pub const BLUR_SHADER: &str = r#"
struct Params {
  width: u32,
  height: u32,
  radius: u32,
  kernel_len: u32,
}

@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> output: array<f32>;
@group(0) @binding(2) var<storage, read> kernel: array<f32>;
@group(0) @binding(3) var<uniform> params: Params;

fn wrap(coord: i32, max: i32) -> i32 {
  var v = coord % max;
  if (v < 0) {
    v = v + max;
  }
  return v;
}

@compute @workgroup_size(16, 16, 1)
fn blur_x(@builtin(global_invocation_id) gid: vec3<u32>) {
  let x = gid.x;
  let y = gid.y;
  if (x >= params.width || y >= params.height) {
    return;
  }
  var acc: f32 = 0.0;
  let w = i32(params.width);
  let base = i32(x);
  for (var i: u32 = 0u; i < params.kernel_len; i = i + 1u) {
    let dx = i32(i) - i32(params.radius);
    let sx = wrap(base + dx, w);
    let idx = u32(sx) + y * params.width;
    acc = acc + input[idx] * kernel[i];
  }
  output[y * params.width + x] = acc;
}

@compute @workgroup_size(16, 16, 1)
fn blur_y(@builtin(global_invocation_id) gid: vec3<u32>) {
  let x = gid.x;
  let y = gid.y;
  if (x >= params.width || y >= params.height) {
    return;
  }
  var acc: f32 = 0.0;
  let h = i32(params.height);
  let base = i32(y);
  for (var i: u32 = 0u; i < params.kernel_len; i = i + 1u) {
    let dy = i32(i) - i32(params.radius);
    let sy = wrap(base + dy, h);
    let idx = u32(x) + u32(sy) * params.width;
    acc = acc + input[idx] * kernel[i];
  }
  output[y * params.width + x] = acc;
}
"#;
