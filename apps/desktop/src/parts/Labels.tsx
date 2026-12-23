// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Cancel01Icon, StarIcon, Tag01Icon } from "@hugeicons/core-free-icons";
import { type KeyboardEvent, useState } from "react";
import { type Thing, useLabels, type Wanted } from "../useLabels";
import { DropDown } from "./DropDown";
import { Icon } from "./Icon";

/** In a list: only what there is. */
export function Marks({ thing }: { thing: Thing }) {
  const { favourite, tags } = useLabels().of(thing);
  return (
    <>
      {favourite && (
        <span className="star" role="img" aria-label="Favourite" title="Favourite">
          <Icon of={StarIcon} size={13} />
        </span>
      )}
      {tags.map((tag) => (
        <span key={tag} className="tag own">{tag}</span>
      ))}
    </>
  );
}

export function StarButton({ thing }: { thing: Thing }) {
  const labels = useLabels();
  const { favourite } = labels.of(thing);
  const words = favourite ? "No longer a favourite" : "Make it a favourite";
  return (
    <button className="ghost square star-button" aria-pressed={favourite} aria-label="Favourite" title={words} onClick={() => labels.save(thing, { favourite: !favourite })}>
      <Icon of={StarIcon} size={16} />
    </button>
  );
}

/** Engines that can fit a field to its text do it better, see the styles. */
const rowsOf = (text: string) => Math.min(6, text.split("\n").reduce((rows, line) => rows + Math.max(1, Math.ceil(line.length / 48)), 0));

/** The user's own tags and note, changed where they are. */
export function OwnWords({ thing }: { thing: Thing }) {
  const labels = useLabels();
  const { tags, note } = labels.of(thing);
  const [tag, setTag] = useState("");
  const [text, setText] = useState<string>();
  const add = () => {
    if (tag.trim()) labels.save(thing, { tags: [...tags, tag] });
    setTag("");
  };
  const keep = () => {
    if (text !== undefined && text.trim() !== note) labels.save(thing, { note: text });
    setText(undefined);
  };
  const leave = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key !== "Escape") return;
    // It leaves the field, not the whole panel.
    event.stopPropagation();
    event.currentTarget.blur();
  };
  return (
    <section className="own-words" aria-label="Your tags and note">
      <div>
        <Icon of={Tag01Icon} size={14} />
        {tags.map((one) => (
          <span key={one} className="tag own">
            {one}
            <button aria-label={`Take the tag ${one} away`} onClick={() => labels.save(thing, { tags: tags.filter((other) => other !== one) })}>
              <Icon of={Cancel01Icon} size={10} />
            </button>
          </span>
        ))}
        <input
          aria-label="Add a tag"
          placeholder="Add a tag"
          list="own-tags"
          maxLength={30}
          value={tag}
          onChange={(event) => setTag(event.target.value)}
          onBlur={add}
          onKeyDown={(event) => (event.key === "Enter" ? add() : leave(event))}
        />
        <datalist id="own-tags">
          {labels.tags.filter((one) => !tags.includes(one)).map((one) => <option key={one} value={one} />)}
        </datalist>
      </div>
      <textarea
        aria-label="Your note"
        placeholder="Add a note, only for you"
        rows={rowsOf(text ?? note)}
        maxLength={2000}
        value={text ?? note}
        onChange={(event) => setText(event.target.value)}
        onBlur={keep}
        onKeyDown={leave}
      />
    </section>
  );
}

/** Lists only favourites, or what has one tag. */
export function OwnPick({ things, wanted, choose }: { things: Thing[]; wanted: Wanted; choose: (wanted: Wanted) => void }) {
  const labels = useLabels();
  const said = things.map(labels.of);
  const tags = [...new Set(said.flatMap((one) => one.tags))].sort();
  const stars = said.some((one) => one.favourite);
  if (!stars && tags.length === 0 && !wanted) return null;
  const chosen = !wanted ? "Favourites and tags" : (wanted.tag ?? "Favourites");
  return (
    <DropDown
      label="Your marks"
      chosen={chosen}
      icon={<Icon of={wanted?.tag ? Tag01Icon : StarIcon} size={15} />}
      on={!!wanted}
      items={[
        { icon: Cancel01Icon, label: "Everything", act: () => choose(undefined) },
        ...(stars ? [{ icon: StarIcon, label: "Favourites", act: () => choose({}) }] : []),
        ...tags.map((tag) => ({ icon: Tag01Icon, label: tag, act: () => choose({ tag }) })),
      ]}
    />
  );
}
