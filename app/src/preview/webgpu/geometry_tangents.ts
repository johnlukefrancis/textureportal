// Path: app/src/preview/webgpu/geometry_tangents.ts
// Description: Tangent generation for WebGPU geometry.

export const computeTangents = (
  positions: Float32Array,
  normals: Float32Array,
  uvs: Float32Array,
  indices: Uint32Array,
): Float32Array => {
  const vertexCount = positions.length / 3;
  const tan1 = new Float32Array(vertexCount * 3);
  const tan2 = new Float32Array(vertexCount * 3);

  const addVec3 = (arr: Float32Array, index: number, x: number, y: number, z: number) => {
    arr[index] += x;
    arr[index + 1] += y;
    arr[index + 2] += z;
  };

  for (let i = 0; i < indices.length; i += 3) {
    const i0 = indices[i];
    const i1 = indices[i + 1];
    const i2 = indices[i + 2];

    const p0 = i0 * 3;
    const p1 = i1 * 3;
    const p2 = i2 * 3;
    const uv0 = i0 * 2;
    const uv1 = i1 * 2;
    const uv2 = i2 * 2;

    const x1 = positions[p1] - positions[p0];
    const y1 = positions[p1 + 1] - positions[p0 + 1];
    const z1 = positions[p1 + 2] - positions[p0 + 2];
    const x2 = positions[p2] - positions[p0];
    const y2 = positions[p2 + 1] - positions[p0 + 1];
    const z2 = positions[p2 + 2] - positions[p0 + 2];

    const s1 = uvs[uv1] - uvs[uv0];
    const t1 = uvs[uv1 + 1] - uvs[uv0 + 1];
    const s2 = uvs[uv2] - uvs[uv0];
    const t2 = uvs[uv2 + 1] - uvs[uv0 + 1];

    const denom = s1 * t2 - s2 * t1;
    if (denom === 0) {
      continue;
    }
    const r = 1.0 / denom;
    const sx = (t2 * x1 - t1 * x2) * r;
    const sy = (t2 * y1 - t1 * y2) * r;
    const sz = (t2 * z1 - t1 * z2) * r;
    const tx = (s1 * x2 - s2 * x1) * r;
    const ty = (s1 * y2 - s2 * y1) * r;
    const tz = (s1 * z2 - s2 * z1) * r;

    addVec3(tan1, p0, sx, sy, sz);
    addVec3(tan1, p1, sx, sy, sz);
    addVec3(tan1, p2, sx, sy, sz);

    addVec3(tan2, p0, tx, ty, tz);
    addVec3(tan2, p1, tx, ty, tz);
    addVec3(tan2, p2, tx, ty, tz);
  }

  const tangents = new Float32Array(vertexCount * 4);
  for (let i = 0; i < vertexCount; i += 1) {
    const nIndex = i * 3;
    const tIndex = i * 3;
    const nX = normals[nIndex];
    const nY = normals[nIndex + 1];
    const nZ = normals[nIndex + 2];
    const tX = tan1[tIndex];
    const tY = tan1[tIndex + 1];
    const tZ = tan1[tIndex + 2];

    const dot = nX * tX + nY * tY + nZ * tZ;
    let tangentX = tX - nX * dot;
    let tangentY = tY - nY * dot;
    let tangentZ = tZ - nZ * dot;
    const length = Math.hypot(tangentX, tangentY, tangentZ) || 1;
    tangentX /= length;
    tangentY /= length;
    tangentZ /= length;

    const bX = nY * tangentZ - nZ * tangentY;
    const bY = nZ * tangentX - nX * tangentZ;
    const bZ = nX * tangentY - nY * tangentX;
    const t2x = tan2[tIndex];
    const t2y = tan2[tIndex + 1];
    const t2z = tan2[tIndex + 2];
    const sign = bX * t2x + bY * t2y + bZ * t2z < 0 ? -1 : 1;

    const outIndex = i * 4;
    tangents[outIndex] = tangentX;
    tangents[outIndex + 1] = tangentY;
    tangents[outIndex + 2] = tangentZ;
    tangents[outIndex + 3] = sign;
  }

  return tangents;
};

export const interleave = (
  positions: Float32Array,
  normals: Float32Array,
  tangents: Float32Array,
  uvs: Float32Array,
): Float32Array => {
  const vertexCount = positions.length / 3;
  const stride = 12;
  const vertices = new Float32Array(vertexCount * stride);
  for (let i = 0; i < vertexCount; i += 1) {
    const p = i * 3;
    const t = i * 4;
    const uv = i * 2;
    const base = i * stride;
    vertices[base] = positions[p];
    vertices[base + 1] = positions[p + 1];
    vertices[base + 2] = positions[p + 2];
    vertices[base + 3] = normals[p];
    vertices[base + 4] = normals[p + 1];
    vertices[base + 5] = normals[p + 2];
    vertices[base + 6] = tangents[t];
    vertices[base + 7] = tangents[t + 1];
    vertices[base + 8] = tangents[t + 2];
    vertices[base + 9] = tangents[t + 3];
    vertices[base + 10] = uvs[uv];
    vertices[base + 11] = uvs[uv + 1];
  }
  return vertices;
};
