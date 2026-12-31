/**
 * What the plugged-in model is known to understand (`registers::Features` in the core). Without a
 * microphone everything counts as known: the controls are off for that reason already.
 */
import type { Change, Features, Snapshot } from "./bindings";

export const ALL_FEATURES: Features = {
  mute: true,
  gain: true,
  monitor: true,
  monitorModes: false,
  headphone: true,
  noiseCancellation: true,
  discreteNc: false,
  eq: true,
  dynamics: true,
  reverb: false,
  lighting: true,
  lightingEffects: false,
  lightingLinkage: true,
};

/** The PD300X: only what its register sweeps showed (#28). */
export const PD300X_FEATURES: Features = {
  ...ALL_FEATURES,
  monitor: false,
  noiseCancellation: false,
  eq: false,
  dynamics: false,
  lighting: false,
  lightingLinkage: false,
};

export function featuresOf(snapshot: Snapshot | undefined): Features {
  return snapshot?.device?.features ?? ALL_FEATURES;
}

/** The model's name, `PD200W` until one is plugged in. */
export function modelOf(snapshot: Snapshot | undefined): string {
  return snapshot?.device?.model ?? "PD200W";
}

/** The feature a change needs, like `changes::setting` in the core. */
export function featureOf(change: Change): keyof Features {
  switch (change.kind) {
    case "mute":
    case "gain":
    case "monitor":
      return change.kind;
    case "monitorMode":
      return "monitorModes";
    case "headphone":
    case "noiseCancellation":
      return change.kind;
    case "ncStrength":
      return "noiseCancellation";
    case "eqBand":
      return "eq";
    case "compressor":
    case "limiter":
      return "dynamics";
    case "reverb":
      return "reverb";
    case "rgbEffect":
      return "lightingEffects";
    case "linkage":
      return "lightingLinkage";
    default:
      return "lighting";
  }
}
