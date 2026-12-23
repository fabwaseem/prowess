// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

/** Lets a thing on the page send a wave through the field of dots behind it. */
const waves = new EventTarget();

export function sendWave(from: Element) {
  const { left, top, width, height } = from.getBoundingClientRect();
  waves.dispatchEvent(new CustomEvent("wave", { detail: { x: left + width / 2, y: top + height / 2 } }));
}

export function onWave(listen: (at: { x: number; y: number }) => void) {
  const heard = (event: Event) => listen((event as CustomEvent<{ x: number; y: number }>).detail);
  waves.addEventListener("wave", heard);
  return () => waves.removeEventListener("wave", heard);
}
