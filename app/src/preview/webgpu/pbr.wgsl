struct Globals {
  view_proj: mat4x4<f32>,
  camera_pos: vec4<f32>,
  params: vec4<f32>,
  params2: vec4<f32>,
};

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var tex_sampler: sampler;
@group(0) @binding(2) var base_tex: texture_2d<f32>;
@group(0) @binding(3) var normal_tex: texture_2d<f32>;
@group(0) @binding(4) var orm_tex: texture_2d<f32>;
@group(0) @binding(5) var height_tex: texture_2d<f32>;

struct VertexInput {
  @location(0) position: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) tangent: vec4<f32>,
  @location(3) uv: vec2<f32>,
};

struct VertexOutput {
  @builtin(position) position: vec4<f32>,
  @location(0) world_pos: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) tangent: vec3<f32>,
  @location(3) tangent_sign: f32,
  @location(4) uv: vec2<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
  var out: VertexOutput;
  out.position = globals.view_proj * vec4<f32>(input.position, 1.0);
  out.world_pos = input.position;
  out.normal = input.normal;
  out.tangent = input.tangent.xyz;
  out.tangent_sign = input.tangent.w;
  out.uv = input.uv;
  return out;
}

fn apply_normal_map(normal_sample: vec3<f32>, normal: vec3<f32>, tangent: vec3<f32>, sign: f32) -> vec3<f32> {
  let n = normalize(normal);
  let t_len = length(tangent);
  if (t_len < 0.001) {
    return n;
  }
  let t = tangent / t_len;
  let b = normalize(cross(n, t)) * sign;
  return normalize(t * normal_sample.x + b * normal_sample.y + n * normal_sample.z);
}

fn unpack_normal_sample(sample: vec3<f32>) -> vec3<f32> {
  var n = sample * 2.0 - 1.0;
  n = vec3<f32>(n.x, -n.y, n.z);
  return n;
}

fn triplanar_uvs(p: vec3<f32>, n: vec3<f32>, scale: f32) -> array<vec2<f32>, 3> {
  let sx = select(-1.0, 1.0, n.x >= 0.0);
  let sy = select(-1.0, 1.0, n.y >= 0.0);
  let sz = select(-1.0, 1.0, n.z >= 0.0);
  let uvX = vec2<f32>(p.z * -sx, p.y) * scale + vec2<f32>(0.5);
  let uvY = vec2<f32>(p.x, p.z * -sy) * scale + vec2<f32>(0.5);
  let uvZ = vec2<f32>(p.x * sz, p.y) * scale + vec2<f32>(0.5);
  return array<vec2<f32>, 3>(uvX, uvY, uvZ);
}

fn triplanar_weights(n: vec3<f32>) -> vec3<f32> {
  let w = pow(abs(n), vec3<f32>(2.0));
  let sum = w.x + w.y + w.z + 1e-5;
  return w / sum;
}
fn build_triplanar_tangent(n: vec3<f32>, u_dir: vec3<f32>) -> vec3<f32> {
  var t = u_dir - n * dot(n, u_dir);
  var t_len = length(t);
  if (t_len < 0.001) {
    let axis = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.9);
    t = axis - n * dot(n, axis);
    t_len = length(t);
  }
  return t / max(t_len, 0.001);
}

fn triplanar_normal(
  uvX: vec2<f32>,
  uvY: vec2<f32>,
  uvZ: vec2<f32>,
  weights: vec3<f32>,
  geom_normal: vec3<f32>,
) -> vec3<f32> {
  let nX = normalize(unpack_normal_sample(textureSample(normal_tex, tex_sampler, uvX).xyz));
  let nY = normalize(unpack_normal_sample(textureSample(normal_tex, tex_sampler, uvY).xyz));
  let nZ = normalize(unpack_normal_sample(textureSample(normal_tex, tex_sampler, uvZ).xyz));

  let sx = select(-1.0, 1.0, geom_normal.x >= 0.0);
  let sy = select(-1.0, 1.0, geom_normal.y >= 0.0);
  let sz = select(-1.0, 1.0, geom_normal.z >= 0.0);

  var tX = build_triplanar_tangent(geom_normal, vec3<f32>(0.0, 0.0, -sx));
  var bX = normalize(cross(geom_normal, tX));
  if (dot(bX, vec3<f32>(0.0, 1.0, 0.0)) < 0.0) {
    bX = -bX;
  }
  let worldX = normalize(tX * nX.x + bX * nX.y + geom_normal * nX.z);

  var tY = build_triplanar_tangent(geom_normal, vec3<f32>(1.0, 0.0, 0.0));
  var bY = normalize(cross(geom_normal, tY));
  if (dot(bY, vec3<f32>(0.0, 0.0, -sy)) < 0.0) {
    bY = -bY;
  }
  let worldY = normalize(tY * nY.x + bY * nY.y + geom_normal * nY.z);

  var tZ = build_triplanar_tangent(geom_normal, vec3<f32>(sz, 0.0, 0.0));
  var bZ = normalize(cross(geom_normal, tZ));
  if (dot(bZ, vec3<f32>(0.0, 1.0, 0.0)) < 0.0) {
    bZ = -bZ;
  }
  let worldZ = normalize(tZ * nZ.x + bZ * nZ.y + geom_normal * nZ.z);

  return normalize(worldX * weights.x + worldY * weights.y + worldZ * weights.z);
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
  return f0 + (vec3<f32>(1.0) - f0) * pow(1.0 - cos_theta, 5.0);
}

fn aces_film(x: vec3<f32>) -> vec3<f32> {
  let a = 2.51;
  let b = 0.03;
  let c = 2.43;
  let d = 0.59;
  let e = 0.14;
  let numerator = x * (a * x + vec3<f32>(b));
  let denominator = x * (c * x + vec3<f32>(d)) + vec3<f32>(e);
  return clamp(numerator / denominator, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn env_gradient(n: vec3<f32>) -> vec3<f32> {
  let sky = vec3<f32>(0.38, 0.46, 0.58);
  let ground = vec3<f32>(0.05, 0.06, 0.08);
  return mix(ground, sky, clamp(n.y * 0.5 + 0.5, 0.0, 1.0));
}

fn distribution_ggx(n: vec3<f32>, h: vec3<f32>, roughness: f32) -> f32 {
  let a = roughness * roughness;
  let a2 = a * a;
  let n_dot_h = max(dot(n, h), 0.0);
  let denom = (n_dot_h * n_dot_h) * (a2 - 1.0) + 1.0;
  return a2 / (3.14159265 * denom * denom);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
  let r = roughness + 1.0;
  let k = (r * r) / 8.0;
  return n_dot_v / (n_dot_v * (1.0 - k) + k);
}

fn geometry_smith(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
  let n_dot_v = max(dot(n, v), 0.0);
  let n_dot_l = max(dot(n, l), 0.0);
  let ggx1 = geometry_schlick_ggx(n_dot_v, roughness);
  let ggx2 = geometry_schlick_ggx(n_dot_l, roughness);
  return ggx1 * ggx2;
}

fn pbr_light(
  n: vec3<f32>,
  v: vec3<f32>,
  l: vec3<f32>,
  light_color: vec3<f32>,
  base_color: vec3<f32>,
  roughness: f32,
  metalness: f32,
) -> vec3<f32> {
  let h = normalize(v + l);
  let n_dot_l = max(dot(n, l), 0.0);
  let n_dot_v = max(dot(n, v), 0.0);
  if (n_dot_l <= 0.0 || n_dot_v <= 0.0) {
    return vec3<f32>(0.0);
  }
  let f0 = mix(vec3<f32>(0.04), base_color, metalness);
  let f = fresnel_schlick(max(dot(h, v), 0.0), f0);
  let d = distribution_ggx(n, h, roughness);
  let g = geometry_smith(n, v, l, roughness);
  let spec = (d * g * f) / (4.0 * n_dot_v * n_dot_l + 0.001);
  let kd = (vec3<f32>(1.0) - f) * (1.0 - metalness);
  let diffuse = kd * base_color / 3.14159265;
  return (diffuse + spec) * light_color * n_dot_l;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
  let mapping_mode = i32(round(globals.params2.z));
  let triplanar_scale = globals.params2.w;
  let inspection_mode = i32(round(globals.camera_pos.w));
  let geom_normal = normalize(input.normal);

  var base_color = vec3<f32>(0.0);
  var orm = vec4<f32>(0.0);
  var n = vec3<f32>(0.0);

  if (mapping_mode == 1) {
    let weights = triplanar_weights(geom_normal);
    let uvs = triplanar_uvs(input.world_pos, geom_normal, triplanar_scale);
    let uvX = uvs[0];
    let uvY = uvs[1];
    let uvZ = uvs[2];
    base_color =
      textureSample(base_tex, tex_sampler, uvX).rgb * weights.x +
      textureSample(base_tex, tex_sampler, uvY).rgb * weights.y +
      textureSample(base_tex, tex_sampler, uvZ).rgb * weights.z;
    orm =
      textureSample(orm_tex, tex_sampler, uvX) * weights.x +
      textureSample(orm_tex, tex_sampler, uvY) * weights.y +
      textureSample(orm_tex, tex_sampler, uvZ) * weights.z;
    n = triplanar_normal(uvX, uvY, uvZ, weights, geom_normal);
  } else {
    base_color = textureSample(base_tex, tex_sampler, input.uv).rgb;
    orm = textureSample(orm_tex, tex_sampler, input.uv);
    let normal_sample = unpack_normal_sample(textureSample(normal_tex, tex_sampler, input.uv).xyz);
    n = apply_normal_map(normal_sample, input.normal, input.tangent, input.tangent_sign);
  }

  if (inspection_mode == 1) {
    return vec4<f32>(pow(base_color, vec3<f32>(1.0 / 2.2)), 1.0);
  }
  if (inspection_mode == 2) {
    return vec4<f32>(textureSample(normal_tex, tex_sampler, input.uv).rgb, 1.0);
  }
  if (inspection_mode == 3) {
    return vec4<f32>(vec3<f32>(orm.r), 1.0);
  }
  if (inspection_mode == 4) {
    return vec4<f32>(vec3<f32>(orm.g), 1.0);
  }
  if (inspection_mode == 5) {
    return vec4<f32>(vec3<f32>(orm.b), 1.0);
  }
  if (inspection_mode == 6) {
    return vec4<f32>(vec3<f32>(textureSample(height_tex, tex_sampler, input.uv).r), 1.0);
  }

  let roughness = clamp(orm.g, 0.04, 1.0);
  let metalness = clamp(orm.b, 0.0, 1.0);
  let ao = clamp(orm.r, 0.0, 1.0);
  let v = normalize(globals.camera_pos.xyz - input.world_pos);

  let intensity = globals.params.z;
  let mode = i32(round(globals.params.w));
  let exposure = max(globals.params2.x, 0.25);
  let env_intensity = max(globals.params2.y, 0.4);
  var light1 = normalize(vec3<f32>(0.6, 0.7, 0.4));
  var light2 = normalize(vec3<f32>(-0.4, 0.3, -0.6));
  var light3 = normalize(vec3<f32>(0.0, -0.6, -0.8));
  var light4 = normalize(vec3<f32>(-0.6, -0.2, -0.7));
  var lightColor1 = vec3<f32>(1.0, 1.0, 1.0);
  var lightColor2 = vec3<f32>(0.45, 0.6, 0.9);
  var lightColor3 = vec3<f32>(0.6, 0.6, 0.6);
  var lightColor4 = vec3<f32>(0.5, 0.55, 0.6);
  if (mode == 1) {
    light1 = normalize(vec3<f32>(0.4, 0.8, 0.2));
    light2 = normalize(vec3<f32>(-0.2, 0.2, -0.7));
    light3 = normalize(vec3<f32>(0.0, -0.4, -0.8));
    lightColor2 = vec3<f32>(0.5, 0.65, 0.95);
    lightColor3 = vec3<f32>(0.5, 0.5, 0.5);
    lightColor4 = vec3<f32>(0.45, 0.55, 0.65);
  } else if (mode == 2) {
    light1 = normalize(vec3<f32>(0.7, 0.5, 0.2));
    light2 = normalize(vec3<f32>(-0.2, 0.1, -0.9));
    light3 = normalize(vec3<f32>(0.0, -0.8, -0.4));
    lightColor1 = vec3<f32>(1.0, 0.95, 0.9);
    lightColor2 = vec3<f32>(0.35, 0.45, 0.7);
    lightColor3 = vec3<f32>(0.35, 0.35, 0.35);
    lightColor4 = vec3<f32>(0.35, 0.4, 0.45);
  }
  light4 = normalize(-light1);
  lightColor1 *= intensity;
  lightColor2 *= intensity;
  lightColor3 *= intensity;
  lightColor4 *= intensity * 0.65;

  let f0 = mix(vec3<f32>(0.04), base_color, metalness);
  let f = fresnel_schlick(max(dot(n, v), 0.0), f0);
  let ambient_strength = 0.08 + (0.05 * intensity);
  let env_diffuse = env_gradient(n) * base_color * ambient_strength * env_intensity;
  let reflection = normalize(reflect(-v, n));
  let env_spec = env_gradient(reflection) * f * (1.0 - roughness * 0.7) * env_intensity;
  let ambient = (env_diffuse + env_spec) * ao + (base_color * 0.025);
  let color =
    pbr_light(n, v, light1, lightColor1, base_color, roughness, metalness)
    + pbr_light(n, v, light2, lightColor2, base_color, roughness, metalness)
    + pbr_light(n, v, light3, lightColor3, base_color, roughness, metalness)
    + pbr_light(n, v, light4, lightColor4, base_color, roughness, metalness);
  let final_color = (ambient + color) * exposure;
  let mapped = aces_film(final_color);
  let gamma = pow(mapped, vec3<f32>(1.0 / 2.2));
  return vec4<f32>(gamma, 1.0);
}
