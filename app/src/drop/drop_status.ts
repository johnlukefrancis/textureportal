// Path: app/src/drop/drop_status.ts
// Description: Drop view status text and state helpers.

import type { DropState } from "./types";

type DropStatus = {
  setStatusText: (text: string) => void;
  setState: (state: DropState) => void;
  setSaving: (saving: boolean) => void;
};

export const createDropStatus = (statusText: HTMLSpanElement | null): DropStatus => {
  const setStatusText = (text: string) => {
    if (statusText) {
      statusText.textContent = text;
    }
  };

  const setState = (state: DropState) => {
    document.body.dataset.state = state;
    if (state === "idle") {
      setStatusText("READY");
    } else if (state === "dragging") {
      setStatusText("DROP");
    }
  };

  const setSaving = (saving: boolean) => {
    document.body.dataset.saving = saving ? "true" : "false";
    if (saving && document.body.dataset.state !== "processing") {
      setStatusText("SAVING");
    }
  };

  return {
    setStatusText,
    setState,
    setSaving,
  };
};
