// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Alert02Icon, CheckmarkBadge01Icon, Download04Icon, Tick02Icon } from "@hugeicons/core-free-icons";
import { useState } from "react";
import { plainSource } from "../api";
import type { Offer, Overview } from "../bindings";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import { OfferDialog } from "./OfferDialog";
import { Week } from "./Week";

/** Something to install. The list of all skills knows more about it. */
type Card = Offer & { installs?: number | null; week?: number | null; official?: boolean; danger?: string | null };

const few = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });
const keyOf = ({ source, path, name }: Offer) => `${source} ${path || name}`;

/** Whether a skill is here, or another one that has its name. */
function whatIsHere(overview: Overview) {
  const sources = new Map(overview.skills.map((skill) => [skill.name, skill.source]));
  return ({ name, source }: Offer) => {
    if (!sources.has(name)) return undefined;
    return sources.get(name) === source ? "installed" : "taken";
  };
}

interface Props {
  offers: Card[];
  /** The list is sorted by how much each has grown. */
  rising?: boolean;
  overview: Overview;
  busy: boolean;
  canInstall: boolean;
  install: (offer: Offer) => void;
}

export function OfferGrid({ offers, rising, overview, busy, canInstall, install }: Props) {
  const [opened, setOpened] = useState<Offer>();
  const here = whatIsHere(overview);
  return (
    <>
      <ul className="cards" aria-label="Skills to install">
        {offers.map((offer) => {
          const { name, installs, week, official, danger } = offer;
          const state = here(offer);
          const installed = state === "installed";
          const serious = danger === "critical" || danger === "high";
          return (
            <li key={keyOf(offer)}>
              <Glyph name={name} size={40} />
              <div className="card-name">
                <h3>
                  <button aria-label={`Look at ${name}`} title={name} onClick={() => setOpened(offer)}>
                    {name}
                  </button>
                  {official && (
                    <span className="official" role="img" aria-label="Official" title="Published by the maker of the product">
                      <Icon of={CheckmarkBadge01Icon} size={15} />
                    </span>
                  )}
                </h3>
                <small title={plainSource(offer.source)}>{plainSource(offer.source)}</small>
              </div>
              <p title={offer.description}>{offer.description}</p>
              <footer>
                {rising && week ? (
                  <Week of={week} what="installs" />
                ) : installs != null && (
                  <span title={`${installs.toLocaleString()} installs, counted by skills.sh`}>
                    <Icon of={Download04Icon} size={14} />
                    {few.format(installs)}
                  </span>
                )}
                {serious && (
                  <span className="tag bad" title="The safety check found something serious. Look at it before you install.">
                    <Icon of={Alert02Icon} size={12} />
                    Danger signs
                  </span>
                )}
                {state === "taken" && (
                  <span className="tag" title="You have another skill with this name">
                    Name in use
                  </span>
                )}
                <button
                  className={installed ? "ghost" : undefined}
                  disabled={busy || installed || !canInstall}
                  title={canInstall ? undefined : "First choose an agent to install for"}
                  aria-label={installed ? `${name} is installed` : `Install ${name}`}
                  onClick={() => install(offer)}
                >
                  {installed && <Icon of={Tick02Icon} size={15} />}
                  {installed ? "Installed" : "Install"}
                </button>
              </footer>
            </li>
          );
        })}
      </ul>
      {opened && (
        <OfferDialog
          offer={opened}
          installed={here(opened) === "installed"}
          install={canInstall ? () => install(opened) : undefined}
          close={() => setOpened(undefined)}
        />
      )}
    </>
  );
}
