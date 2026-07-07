// Path: app/src/preview/webgpu/geometry.ts
// Description: WebGPU geometry assembly.

import type { GeometryType } from "../types/geometry_types";

import { buildBox, buildSphere, type RawGeometry } from "./geometry_raw";
import { computeTangents, interleave } from "./geometry_tangents";

export type GeometryData = {
  vertices: Float32Array;
  indices: Uint32Array;
  indexCount: number;
};

export const createGeometryData = (type: GeometryType): GeometryData => {
  let raw: RawGeometry;
  switch (type) {
    case "cube":
      raw = buildBox(1.2, 1.2, 1.2);
      break;
    case "plane":
      raw = buildBox(1.8, 1.8, 0.08);
      break;
    case "sphere":
    default:
      raw = buildSphere(0.9, 64, 48);
      break;
  }
  const positions = new Float32Array(raw.positions);
  const normals = new Float32Array(raw.normals);
  const uvs = new Float32Array(raw.uvs);
  const indices = new Uint32Array(raw.indices);
  const tangents = computeTangents(positions, normals, uvs, indices);
  const vertices = interleave(positions, normals, tangents, uvs);
  return {
    vertices,
    indices,
    indexCount: indices.length,
  };
};
