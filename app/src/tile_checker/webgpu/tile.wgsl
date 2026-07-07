struct Globals {
  view_pan: vec4f,
  params: vec4f,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var tile_sampler: sampler;
@group(0) @binding(2) var tile_texture: texture_2d<f32>;

struct VSOut {
  @builtin(position) position: vec4f,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VSOut {
  var positions = array<vec2f, 6>(
    vec2f(-1.0, -1.0),
    vec2f(1.0, -1.0),
    vec2f(-1.0, 1.0),
    vec2f(-1.0, 1.0),
    vec2f(1.0, -1.0),
    vec2f(1.0, 1.0),
  );
  var out: VSOut;
  let pos = positions[vertex_index];
  out.position = vec4f(pos, 0.0, 1.0);
  return out;
}

@fragment
fn fs_main(in: VSOut) -> @location(0) vec4f {
  let viewport = globals.view_pan.xy;
  let pan = globals.view_pan.zw;
  let zoom = max(0.001, globals.params.x);
  let tiles_per_view = globals.params.y;
  let seam_overlay = globals.params.z;
  let seam_width_px = globals.params.w;

  let min_side = max(1.0, min(viewport.x, viewport.y));
  let pixel = in.position.xy;
  let centered = (pixel - 0.5 * viewport) / min_side;
  let tile_uv = centered * (tiles_per_view / zoom) + pan;
  var color = textureSample(tile_texture, tile_sampler, tile_uv);

  if (seam_overlay > 0.5) {
    let f = fract(tile_uv);
    let edge = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
    let seam_width = (seam_width_px / min_side) * (tiles_per_view / zoom);
    let line = smoothstep(seam_width, 0.0, edge);
    let line_color = vec3f(0.05, 0.07, 0.1);
    color = vec4f(mix(color.rgb, line_color, line * 0.45), color.a);
  }

  return color;
}
