// Path: app/src/tile_checker/core/urls.ts
// Description: Tile checker asset URL helpers.

import type {
  TileCheckerResultPayload,
  TileCheckerUrlCandidates,
} from "../types";
import { buildOutputUrlCandidates } from "../../platform/artifacts";

const buildWebgpuBaseColorUrls = (requestId: string): string[] => {
  return buildOutputUrlCandidates(requestId, "BaseColor.png");
};

export const buildTileCheckerUrls = (
  payload: TileCheckerResultPayload,
): TileCheckerUrlCandidates => {
  return { baseColor: buildWebgpuBaseColorUrls(payload.request_id) };
};
