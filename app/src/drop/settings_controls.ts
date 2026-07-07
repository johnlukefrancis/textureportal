// Path: app/src/drop/settings_controls.ts
// Description: Drop settings UI controls.

type SliderControl = {
  getValue: () => number;
  setValue: (value: number) => void;
  setOverridden: (overridden: boolean) => void;
};

type ModeControl<T extends string> = {
  getValue: () => T;
  reset: () => void;
  setValue: (value: T) => void;
  setOverridden: (overridden: boolean) => void;
};

const toFixed = (value: number, precision: number) => Number(value).toFixed(precision);

export const setupSlider = (
  inputId: string,
  outputId: string,
  defaultValue: number,
  precision = 1,
): SliderControl => {
  const input = document.querySelector<HTMLInputElement>(`#${inputId}`);
  const output = document.querySelector<HTMLOutputElement>(`#${outputId}`);
  if (!input || !output) {
    throw new Error(`Missing slider elements for ${inputId}.`);
  }
  let overridden = false;
  const render = (value: number) => {
    output.textContent = `${toFixed(value, precision)}${overridden ? "*" : ""}`;
  };
  const sync = (value: number) => {
    input.value = String(value);
    render(value);
  };
  const read = () => Number(input.value);
  const update = () => {
    overridden = true;
    render(read());
  };
  sync(defaultValue);
  input.addEventListener("input", update);
  return {
    getValue: read,
    setValue: sync,
    setOverridden: (next) => {
      overridden = next;
      render(read());
    },
  };
};

export const setupModeButton = <T extends string>(options: {
  id: string;
  label: string;
  values: T[];
  display: string[];
  defaultIndex: number;
  onChange?: (value: T) => void;
}): ModeControl<T> => {
  const button = document.querySelector<HTMLButtonElement>(`#${options.id}`);
  if (!button) {
    throw new Error(`Missing mode button ${options.id}.`);
  }
  let index = options.defaultIndex;
  let overridden = false;
  const apply = () => {
    button.textContent = `${options.label}: ${options.display[index]}${overridden ? "*" : ""}`;
    button.dataset.value = options.values[index];
    button.dataset.index = String(index);
  };
  const advance = () => {
    index = (index + 1) % options.values.length;
    overridden = true;
    apply();
    options.onChange?.(options.values[index]);
  };
  const setValue = (value: T) => {
    const nextIndex = options.values.indexOf(value);
    if (nextIndex < 0) {
      index = options.defaultIndex;
    } else {
      index = nextIndex;
    }
    apply();
  };
  apply();
  button.addEventListener("click", advance);
  return {
    getValue: () => options.values[index],
    reset: () => {
      index = options.defaultIndex;
      overridden = false;
      apply();
    },
    setValue,
    setOverridden: (next) => {
      overridden = next;
      apply();
    },
  };
};

export type { ModeControl, SliderControl };
