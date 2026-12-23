// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Download04Icon } from "@hugeicons/core-free-icons";
import { useEffect, useState } from "react";
import { api, plainSource } from "../api";
import type { Details, Offer } from "../bindings";
import { Dialog } from "./Dialog";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";
import { Markdown } from "./Markdown";
import { SkillBody } from "./SkillBody";

interface Props {
  offer: Offer;
  installed: boolean;
  /** Absent when no agent is chosen. */
  install?: () => void;
  close: () => void;
}

/** Everything about a skill before it is installed. */
export function OfferDialog({ offer, installed, install, close }: Props) {
  const [details, setDetails] = useState<Details>();
  /** The instructions, which are here before everything is checked. */
  const [early, setEarly] = useState<string>();
  const [problem, setProblem] = useState<string>();
  useEffect(() => {
    let current = true;
    let complete = false;
    const path = offer.path || offer.name;
    // Best effort, and too late once everything is here.
    api.glance(offer.source, path).then((text) => current && !complete && text && setEarly(text), () => undefined);
    api.inspect(offer.source, path).then(
      (found) => {
        complete = true;
        if (current) setDetails(found);
      },
      (error) => current && setProblem(String(error)),
    );
    return () => {
      current = false;
    };
  }, [offer]);

  return (
    <Dialog wide title={offer.name} close={close}>
      {(leave) => (
        <>
          <div className="offer-body">
            <div className="offer-head">
              <Glyph name={offer.name} size={60} />
              <div>
                <p className="soft">{plainSource(offer.source)}</p>
                <p>{details?.description ?? offer.description}</p>
              </div>
            </div>
            {problem && <p className="hint bad">{problem}</p>}
            {details ? (
              <SkillBody details={details} read={api.readInspected} early={early} />
            ) : (
              !problem && (
                <div className="body">
                  <p className="tabs soft waiting" role="status">
                    {early ? "Checking all of its files…" : "Fetching it…"}
                  </p>
                  {early && <Markdown text={early} />}
                </div>
              )
            )}
          </div>
          <footer>
            <span className="soft">Nothing is installed by looking.</span>
            <button onClick={leave}>Back</button>
            <button
              className="primary"
              disabled={installed || !install || !details}
              onClick={() => {
                leave();
                install?.();
              }}
            >
              <Icon of={Download04Icon} />
              {installed ? "Installed" : "Install"}
            </button>
          </footer>
        </>
      )}
    </Dialog>
  );
}
