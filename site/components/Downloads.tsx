// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

"use client";

import { AppleIcon, ComputerTerminal01Icon, Download04Icon, WindowsNewIcon } from "@hugeicons/core-free-icons";
import * as m from "motion/react-m";
import { useState } from "react";
import { useDevice } from "../lib/device";
import type { System } from "../lib/release";
import { CopyButton } from "./CopyButton";
import css from "./Downloads.module.css";
import { Icon } from "./Icon";

const CARDS: { system: System; name: string; icon: typeof AppleIcon; needs: string; button: string; steps: string[] }[] = [
  { system: "windows", name: "Windows", icon: WindowsNewIcon, needs: "64-bit, Intel or AMD", button: "Download the installer", steps: ["Open the downloaded file.", "Windows warns you, as the app has no Microsoft certificate yet. Choose More info, then Run anyway."] },
  { system: "macos", name: "macOS", icon: AppleIcon, needs: "macOS 14.5 or newer, Apple silicon", button: "Download the disk image", steps: ["Drag Prowess to Applications and open it once.", "macOS stops it, as it has no Apple certificate yet. Allow it in System Settings, under Privacy & Security."] },
  { system: "linux", name: "Linux", icon: ComputerTerminal01Icon, needs: "Ubuntu 22.04, Debian 13 or newer", button: "Download the .deb package", steps: ["Install the package, for example with sudo apt install ./Prowess_*.deb"] },
  { system: "linux-arm", name: "Linux on ARM", icon: ComputerTerminal01Icon, needs: "Ubuntu 22.04, Debian 13 or newer", button: "Download the .deb package", steps: ["Install the package, for example with sudo apt install ./Prowess_*.deb"] },
  { system: "windows-arm", name: "Windows on ARM", icon: WindowsNewIcon, needs: "Snapdragon and other ARM processors", button: "Download the installer", steps: ["Open the downloaded file.", "Windows warns you, as the app has no Microsoft certificate yet. Choose More info, then Run anyway."] },
  { system: "fedora", name: "Fedora", icon: ComputerTerminal01Icon, needs: "The .rpm package", button: "Download the .rpm package", steps: ["Install the package with sudo dnf install ./Prowess-*.rpm"] },
  { system: "fedora-arm", name: "Fedora on ARM", icon: ComputerTerminal01Icon, needs: "The .rpm package", button: "Download the .rpm package", steps: ["Install the package with sudo dnf install ./Prowess-*.rpm"] },
];
const BUILD = "cargo install --locked --git https://github.com/fabwaseem/prowess prowess-cli";

/** `systems` are those that the newest release has a file for. */
export function Downloads({ sizes, systems }: { sizes: Partial<Record<System, number>>; systems: System[] }) {
  const device = useDevice();
  const [started, setStarted] = useState<System>();
  const mine = device.system ?? "windows";
  const size = (system: System) => (sizes[system] ? `${(sizes[system] / 1e6).toFixed(1)} MB` : undefined);
  const main = CARDS.find(({ system }) => system === mine)!;

  return (
    <>
      <div className={css.systems}>
        <m.div key={main.system} layoutId={`card-${main.system}`} className={`${css.main} dark`}>
          <div className={css.name}>
            <Icon icon={main.icon} size={52} />
            {device.system && <span>Your computer</span>}
          </div>
          <h3>{main.name}</h3>
          <p>{device.intelMac ? "This Mac seems to have an Intel processor. The app needs Apple silicon, but the command line below works." : main.needs}</p>
          <a className="button gold" href={`/download/${main.system}`} onClick={() => setStarted(main.system)}>
            <Icon icon={Download04Icon} />{main.button}{size(main.system) && <small>{size(main.system)}</small>}
          </a>
          <div className={css.steps} aria-live="polite">
            <p>{started === main.system ? "Your download has started. Next:" : "After the download:"}</p>
            <ol>{main.steps.map((step) => <li key={step}>{step}</li>)}</ol>
          </div>
        </m.div>
        <ul className={css.others}>
          {CARDS.filter(({ system }) => system !== mine && systems.includes(system)).map(({ system, name, icon, needs }) => (
            <m.li key={system} layoutId={`card-${system}`}>
              <a href={`/download/${system}`} aria-label={`Download for ${name}`}>
                <Icon icon={icon} size={30} />
                <span><b>{name}</b><small>{needs}</small></span>
                <em>{size(system)}</em>
                <Icon icon={Download04Icon} size={20} className={css.arrow} />
              </a>
            </m.li>
          ))}
        </ul>
      </div>
      {device.phone && <p className={css.phone}>Prowess runs on computers. Copy the address and open it on yours. <CopyButton className="button" text="https://github.com/fabwaseem/prowess" /></p>}
      <div className={css.build}>
        <p>Only the command line, built with Rust 1.89 or newer</p>
        <code>{BUILD}</code>
        <CopyButton text={BUILD} className="button" />
      </div>
    </>
  );
}
