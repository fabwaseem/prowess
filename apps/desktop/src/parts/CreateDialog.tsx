// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { FolderAddIcon } from "@hugeicons/core-free-icons";
import { type FormEvent, useState } from "react";
import { Dialog } from "./Dialog";
import { Glyph } from "./Glyph";
import { Icon } from "./Icon";

/** The rule of the Agent Skills specification. */
const NAME = /^(?=.{1,64}$)[a-z0-9]+(-[a-z0-9]+)*$/;

interface Props {
  create: (name: string, description: string) => void;
  close: () => void;
}

/** Starts a skill of one's own. */
export function CreateDialog({ create, close }: Props) {
  const [name, setName] = useState("");
  const [about, setAbout] = useState("");
  const wrong = name !== "" && !NAME.test(name);
  return (
    <Dialog title="New skill" close={close}>
      {(leave) => (
        <form
          className="create"
          onSubmit={(event: FormEvent) => {
            event.preventDefault();
            leave();
            create(name, about.trim());
          }}
        >
          <div className="create-fields">
            <Glyph name={name || "new"} size={52} />
            <label htmlFor="new-name">Name</label>
            <input
              id="new-name"
              value={name}
              spellCheck={false}
              placeholder="release-notes"
              aria-invalid={wrong || undefined}
              aria-describedby="new-name-rule"
              // Spaces are what people type first.
              onChange={(event) => setName(event.target.value.toLowerCase().replace(/[\s_]+/g, "-"))}
            />
            <small id="new-name-rule" className={wrong ? "bad" : "soft"}>
              Lowercase letters and digits, with single hyphens between words.
            </small>
            <label htmlFor="new-about">When should an agent use it?</label>
            <textarea
              id="new-about"
              rows={3}
              maxLength={1024}
              value={about}
              placeholder="Writes release notes from the commits since the last tag. Use it when a release is being prepared."
              onChange={(event) => setAbout(event.target.value)}
            />
            <small className="soft">Agents decide by this text alone, so say what it does and when.</small>
          </div>
          <footer>
            <span className="soft">You choose the folder next.</span>
            <button type="button" onClick={leave}>
              Cancel
            </button>
            <button className="primary" disabled={!NAME.test(name) || !about.trim()}>
              <Icon of={FolderAddIcon} />
              Create
            </button>
          </footer>
        </form>
      )}
    </Dialog>
  );
}
