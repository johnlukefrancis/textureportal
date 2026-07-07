// Path: crates/textureportal_core/src/gpu/resample_shader.rs
// Description: WGSL resampling kernels for wrapped scale-space work.

pub const WORKGROUP_SIZE: u32 = 16;

pub const RESAMPLE_SHADER: &str = r#"
struct ResampleParams {
    input_width: u32,
    input_height: u32,
    output_width: u32,
    output_height: u32,
    scale: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<storage, read> input_image: array<f32>;
@group(0) @binding(1) var<storage, read_write> output_image: array<f32>;
@group(0) @binding(2) var<uniform> params: ResampleParams;

fn wrap_index(value: i32, size: u32) -> u32 {
    let signed_size = i32(size);
    let first = value % signed_size;
    return u32((first + signed_size) % signed_size);
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * clamp(t, 0.0, 1.0);
}

@compute @workgroup_size(16, 16, 1)
fn downsample_average(@builtin(global_invocation_id) id: vec3<u32>) {
    let x = id.x;
    let y = id.y;
    if (x >= params.output_width || y >= params.output_height) {
        return;
    }

    var sum = 0.0;
    for (var yy = 0u; yy < params.scale; yy = yy + 1u) {
        for (var xx = 0u; xx < params.scale; xx = xx + 1u) {
            let sx = (x * params.scale + xx) % params.input_width;
            let sy = (y * params.scale + yy) % params.input_height;
            sum = sum + input_image[sy * params.input_width + sx];
        }
    }
    output_image[y * params.output_width + x] =
        sum / f32(params.scale * params.scale);
}

@compute @workgroup_size(16, 16, 1)
fn upsample_bilinear(@builtin(global_invocation_id) id: vec3<u32>) {
    let x = id.x;
    let y = id.y;
    if (x >= params.output_width || y >= params.output_height) {
        return;
    }

    let src_x = (f32(x) + 0.5) * f32(params.input_width) / f32(max(params.output_width, 1u)) - 0.5;
    let src_y = (f32(y) + 0.5) * f32(params.input_height) / f32(max(params.output_height, 1u)) - 0.5;
    let x0 = i32(floor(src_x));
    let y0 = i32(floor(src_y));
    let x1 = x0 + 1;
    let y1 = y0 + 1;
    let tx = src_x - f32(x0);
    let ty = src_y - f32(y0);

    let wrapped_x0 = wrap_index(x0, params.input_width);
    let wrapped_x1 = wrap_index(x1, params.input_width);
    let wrapped_y0 = wrap_index(y0, params.input_height);
    let wrapped_y1 = wrap_index(y1, params.input_height);

    let top = lerp(
        input_image[wrapped_y0 * params.input_width + wrapped_x0],
        input_image[wrapped_y0 * params.input_width + wrapped_x1],
        tx,
    );
    let bottom = lerp(
        input_image[wrapped_y1 * params.input_width + wrapped_x0],
        input_image[wrapped_y1 * params.input_width + wrapped_x1],
        tx,
    );
    output_image[y * params.output_width + x] = lerp(top, bottom, ty);
}
"#;
