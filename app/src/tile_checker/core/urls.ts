// Path: app/src/tile_checker/core/urls.ts
// Description: Tile checker asset URL helpers.

import type {
  TileCheckerResultPayload,
  TileCheckerUrlCandidates,
} from "../types";
import { appendProtocolPath, buildProtocolBases } from "../../shared/protocol_urls";

const buildWebgpuBaseColorUrls = (requestId: string): string[] => {
  const bases = buildProtocolBases("tp-out", requestId);
  return appendProtocolPath(bases, "BaseColor.png");
};

export const buildTileCheckerUrls = (
  payload: TileCheckerResultPayload,
): TileCheckerUrlCandidates => {
  return { baseColor: buildWebgpuBaseColorUrls(payload.request_id) };
};
