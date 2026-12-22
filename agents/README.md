# Repro for AI agents

[skills/repro/SKILL.md](skills/repro/SKILL.md) teaches an AI agent to use Repro: when to reach for it, the commands, how to read the result and what to be careful about. It is written for agents that can run commands, such as Claude Code, Cursor, Codex or GitHub Copilot's agent mode.

## Install it as a skill

Agents that support skills load it by itself when a task needs it. For Claude Code, put it in your skills folder.

macOS and Linux:

```sh
mkdir -p ~/.claude/skills/repro
curl -fsSL https://raw.githubusercontent.com/Mantitup-Org/repro/main/agents/skills/repro/SKILL.md -o ~/.claude/skills/repro/SKILL.md
```

Windows (PowerShell):

```powershell
New-Item -ItemType Directory -Force "$HOME\.claude\skills\repro" | Out-Null
Invoke-WebRequest https://raw.githubusercontent.com/Mantitup-Org/repro/main/agents/skills/repro/SKILL.md -OutFile "$HOME\.claude\skills\repro\SKILL.md"
```

To share it with everyone working on one project, put it in that project's `.claude/skills/repro/` folder instead.

## Use it with any other agent

Point the agent at the file, or paste it into the agent's instructions, such as `AGENTS.md` or a rules file:

```text
Use Repro to make a minimal reproduction of this bug. First read
https://raw.githubusercontent.com/Mantitup-Org/repro/main/agents/skills/repro/SKILL.md
and follow it.
```

## Keep it accurate

The file describes the command-line interface. When an option, an exit code or the output changes, update it in the same change.
