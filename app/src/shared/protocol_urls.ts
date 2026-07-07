// Path: app/src/shared/protocol_urls.ts
// Description: Helpers for protocol URL construction.

export const buildProtocolBases = (scheme: string, id: string): string[] => {
  const encoded = encodeURIComponent(id);
  const candidates: string[] = [];
  const protocol = window.location.protocol;
  if (protocol === "http:" || protocol === "https:") {
    candidates.push(`${protocol}//${scheme}.localhost/${encoded}`);
    if (protocol !== "http:") {
      candidates.push(`http://${scheme}.localhost/${encoded}`);
    }
    if (protocol !== "https:") {
      candidates.push(`https://${scheme}.localhost/${encoded}`);
    }
  }
  candidates.push(`${scheme}://localhost/${encoded}`);
  return Array.from(new Set(candidates));
};

export const appendProtocolPath = (bases: string[], path: string): string[] =>
  bases.map((base) => `${base}/${path}`);
