// Path: app/src/preview/webgpu/camera_math.ts
// Description: WebGPU camera math helpers.

export type Vec3 = {
  x: number;
  y: number;
  z: number;
};

export const createVec3 = (x = 0, y = 0, z = 0): Vec3 => ({ x, y, z });

export const setVec3 = (out: Vec3, x: number, y: number, z: number) => {
  out.x = x;
  out.y = y;
  out.z = z;
};

export const subtractVec3 = (out: Vec3, a: Vec3, b: Vec3) => {
  out.x = a.x - b.x;
  out.y = a.y - b.y;
  out.z = a.z - b.z;
};

export const crossVec3 = (out: Vec3, a: Vec3, b: Vec3) => {
  const ax = a.x;
  const ay = a.y;
  const az = a.z;
  const bx = b.x;
  const by = b.y;
  const bz = b.z;
  out.x = ay * bz - az * by;
  out.y = az * bx - ax * bz;
  out.z = ax * by - ay * bx;
};

export const lengthVec3 = (v: Vec3) => Math.hypot(v.x, v.y, v.z);

export const normalizeVec3 = (out: Vec3, v: Vec3) => {
  const len = lengthVec3(v);
  if (len < 1e-6) {
    out.x = 0;
    out.y = 0;
    out.z = 0;
    return;
  }
  out.x = v.x / len;
  out.y = v.y / len;
  out.z = v.z / len;
};

export const lookAt = (out: Float32Array, eye: Vec3, target: Vec3, up: Vec3) => {
  const z = createVec3();
  subtractVec3(z, eye, target);
  normalizeVec3(z, z);

  const x = createVec3();
  crossVec3(x, up, z);
  normalizeVec3(x, x);

  const y = createVec3();
  crossVec3(y, z, x);

  out[0] = x.x;
  out[1] = y.x;
  out[2] = z.x;
  out[3] = 0;
  out[4] = x.y;
  out[5] = y.y;
  out[6] = z.y;
  out[7] = 0;
  out[8] = x.z;
  out[9] = y.z;
  out[10] = z.z;
  out[11] = 0;
  out[12] = -(x.x * eye.x + x.y * eye.y + x.z * eye.z);
  out[13] = -(y.x * eye.x + y.y * eye.y + y.z * eye.z);
  out[14] = -(z.x * eye.x + z.y * eye.y + z.z * eye.z);
  out[15] = 1;
};

export const perspective = (
  out: Float32Array,
  fovY: number,
  aspect: number,
  near: number,
  far: number,
) => {
  const f = 1 / Math.tan(fovY / 2);
  out[0] = f / aspect;
  out[1] = 0;
  out[2] = 0;
  out[3] = 0;
  out[4] = 0;
  out[5] = f;
  out[6] = 0;
  out[7] = 0;
  out[8] = 0;
  out[9] = 0;
  out[10] = (far + near) / (near - far);
  out[11] = -1;
  out[12] = 0;
  out[13] = 0;
  out[14] = (2 * far * near) / (near - far);
  out[15] = 0;
};

export const multiplyMat4 = (out: Float32Array, a: Float32Array, b: Float32Array) => {
  for (let row = 0; row < 4; row += 1) {
    const row0 = a[row];
    const row1 = a[row + 4];
    const row2 = a[row + 8];
    const row3 = a[row + 12];
    out[row] = row0 * b[0] + row1 * b[1] + row2 * b[2] + row3 * b[3];
    out[row + 4] = row0 * b[4] + row1 * b[5] + row2 * b[6] + row3 * b[7];
    out[row + 8] = row0 * b[8] + row1 * b[9] + row2 * b[10] + row3 * b[11];
    out[row + 12] = row0 * b[12] + row1 * b[13] + row2 * b[14] + row3 * b[15];
  }
};
