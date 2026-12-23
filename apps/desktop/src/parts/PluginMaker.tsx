// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { FolderAddIcon } from "@hugeicons/core-free-icons";
import { type FormEvent, useState } from "react";
import type { PluginRecipe, SetView } from "../bindings";
import { Dialog } from "./Dialog";
import { Icon } from "./Icon";

const NAME = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const plain = (text: string) =>
  text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

interface Props {
  set: SetView;
  make: (recipe: PluginRecipe) => void;
  close: () => void;
}

/** Makes one plugin out of the skills and servers of a set. */
export function PluginMaker({ set, make, close }: Props) {
  const [name, setName] = useState(plain(set.name));
  const [description, setDescription] = useState("");
  const [author, setAuthor] = useState("");
  const [license, setLicense] = useState("");
  const of = (kind: string) => set.members.filter((one) => one.kind === kind && one.on !== null).map((one) => one.name);
  const [skills, servers, plugins] = [of("skill"), of("server"), of("plugin")];
  const ready = NAME.test(name) && description.trim() !== "" && skills.length + servers.length > 0;
  return (
    <Dialog title={`Make a plugin from ${set.name}`} close={close}>
      {(leave) => (
        <form
          className="create"
          onSubmit={(event: FormEvent) => {
            event.preventDefault();
            leave();
            make({ name, description, skills, servers, author, license });
          }}
        >
          <div className="create-fields">
            <p>
              Others install {[...skills, ...servers].join(", ") || "nothing yet"} with one command. Keys are left out.
              {plugins.length > 0 && ` Plugins cannot be in a plugin, so ${plugins.join(", ")} stays out.`}
            </p>
            <label htmlFor="plugin-name">Name</label>
            <input
              id="plugin-name"
              value={name}
              spellCheck={false}
              aria-invalid={(name !== "" && !NAME.test(name)) || undefined}
              onChange={(event) => setName(event.target.value.toLowerCase().replace(/[\s_]+/g, "-"))}
            />
            <label htmlFor="plugin-about">What is it for?</label>
            <textarea id="plugin-about" rows={2} value={description} onChange={(event) => setDescription(event.target.value)} />
            <label htmlFor="plugin-author">Your name, if you want it in there</label>
            <input id="plugin-author" value={author} onChange={(event) => setAuthor(event.target.value)} />
            <label htmlFor="plugin-license">Licence, such as MIT</label>
            <input id="plugin-license" value={license} spellCheck={false} onChange={(event) => setLicense(event.target.value)} />
          </div>
          <footer>
            <span className="soft">You choose the folder next.</span>
            <button type="button" onClick={leave}>
              Cancel
            </button>
            <button className="primary" disabled={!ready}>
              <Icon of={FolderAddIcon} />
              Make
            </button>
          </footer>
        </form>
      )}
    </Dialog>
  );
}
