// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

import { Robot01Icon } from "@hugeicons/core-free-icons";
import { DropDown } from "./DropDown";
import { AgentIcon, Icon } from "./Icon";

/** More would fill several lines as buttons. */
export const FEW = 6;

interface Props {
  agents: { id: string; name: string; size: number }[];
  /** All of them if there is none. */
  chosen?: string;
  choose: (agent?: string) => void;
}

/** The agents as a list that drops down. */
export function AgentDrop({ agents, chosen, choose }: Props) {
  const one = agents.find((agent) => agent.id === chosen);
  return (
    <DropDown
      label="Agent"
      chosen={one?.name ?? "All agents"}
      on={!!one}
      icon={one ? <AgentIcon id={one.id} size={15} /> : <Icon of={Robot01Icon} size={15} />}
      items={[
        { icon: Robot01Icon, label: "All agents", chosen: !one, act: () => choose() },
        ...agents.map(({ id, name, size }, index) => ({
          icon: Robot01Icon,
          agent: id,
          label: name,
          note: size.toLocaleString(),
          chosen: id === chosen,
          apart: index === 0,
          act: () => choose(id),
        })),
      ]}
    />
  );
}
