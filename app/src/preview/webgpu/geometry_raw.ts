// Path: app/src/preview/webgpu/geometry_raw.ts
// Description: Raw geometry data for WebGPU.

export type RawGeometry = {
  positions: number[];
  normals: number[];
  uvs: number[];
  indices: number[];
};

const pushVertex = (
  raw: RawGeometry,
  position: [number, number, number],
  normal: [number, number, number],
  uv: [number, number],
) => {
  raw.positions.push(position[0], position[1], position[2]);
  raw.normals.push(normal[0], normal[1], normal[2]);
  raw.uvs.push(uv[0], uv[1]);
};

const addQuad = (
  raw: RawGeometry,
  corners: [number, number, number][],
  normal: [number, number, number],
) => {
  const startIndex = raw.positions.length / 3;
  const uvs: [number, number][] = [
    [0, 0],
    [1, 0],
    [1, 1],
    [0, 1],
  ];
  corners.forEach((corner, index) => {
    pushVertex(raw, corner, normal, uvs[index]);
  });
  raw.indices.push(
    startIndex,
    startIndex + 1,
    startIndex + 2,
    startIndex,
    startIndex + 2,
    startIndex + 3,
  );
};

export const buildBox = (width: number, height: number, depth: number): RawGeometry => {
  const raw: RawGeometry = { positions: [], normals: [], uvs: [], indices: [] };
  const w = width / 2;
  const h = height / 2;
  const d = depth / 2;

  addQuad(
    raw,
    [
      [w, -h, -d],
      [w, h, -d],
      [w, h, d],
      [w, -h, d],
    ],
    [1, 0, 0],
  );
  addQuad(
    raw,
    [
      [-w, -h, d],
      [-w, h, d],
      [-w, h, -d],
      [-w, -h, -d],
    ],
    [-1, 0, 0],
  );
  addQuad(
    raw,
    [
      [-w, h, -d],
      [-w, h, d],
      [w, h, d],
      [w, h, -d],
    ],
    [0, 1, 0],
  );
  addQuad(
    raw,
    [
      [-w, -h, d],
      [-w, -h, -d],
      [w, -h, -d],
      [w, -h, d],
    ],
    [0, -1, 0],
  );
  addQuad(
    raw,
    [
      [-w, -h, d],
      [w, -h, d],
      [w, h, d],
      [-w, h, d],
    ],
    [0, 0, 1],
  );
  addQuad(
    raw,
    [
      [w, -h, -d],
      [-w, -h, -d],
      [-w, h, -d],
      [w, h, -d],
    ],
    [0, 0, -1],
  );

  return raw;
};

export const buildSphere = (
  radius: number,
  widthSegments: number,
  heightSegments: number,
): RawGeometry => {
  const raw: RawGeometry = { positions: [], normals: [], uvs: [], indices: [] };
  for (let y = 0; y <= heightSegments; y += 1) {
    const v = y / heightSegments;
    const theta = v * Math.PI;
    const sinTheta = Math.sin(theta);
    const cosTheta = Math.cos(theta);
    for (let x = 0; x <= widthSegments; x += 1) {
      const u = x / widthSegments;
      const phi = u * Math.PI * 2;
      const sinPhi = Math.sin(phi);
      const cosPhi = Math.cos(phi);
      const px = radius * cosPhi * sinTheta;
      const py = radius * cosTheta;
      const pz = radius * sinPhi * sinTheta;
      const nx = cosPhi * sinTheta;
      const ny = cosTheta;
      const nz = sinPhi * sinTheta;
      raw.positions.push(px, py, pz);
      raw.normals.push(nx, ny, nz);
      raw.uvs.push(u, 1 - v);
    }
  }

  const columns = widthSegments + 1;
  for (let y = 0; y < heightSegments; y += 1) {
    for (let x = 0; x < widthSegments; x += 1) {
      const a = columns * y + x;
      const b = columns * (y + 1) + x;
      raw.indices.push(a, b, a + 1);
      raw.indices.push(b, b + 1, a + 1);
    }
  }

  return raw;
};
