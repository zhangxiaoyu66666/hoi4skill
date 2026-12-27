# Install hoi4-mod-maker As An Agent Skill

`hoi4-mod-maker` is packaged as a standard `SKILL.md` Agent Skill. The release zip also includes the Windows `hoi4skill.exe` binary under the skill folder so agents can use the Rust backend without rebuilding first.

Version 0.40.0 adds structured authoring with `schema` and `apply-ir`, custom modifier definitions, and more precise validation reports. See the [changelog](CHANGELOG.md) for the changes since v0.30.7.

## Download

Download `hoi4skill-agent-skill-v*.zip` from [GitHub Releases](https://github.com/zhangxiaoyu66666/hoi4skill/releases/latest) for the complete Windows x64 installation. The standalone `hoi4skill-windows-x64.exe` is for CLI users. Installing the skill from the source tree requires a separate CLI build.

## Codex

In Codex, ask the built-in skill installer to install the GitHub skill path:

```text
$skill-installer install https://github.com/zhangxiaoyu66666/hoi4skill/tree/main/hoi4-mod-maker
```

For manual installation, copy the skill folder to:

```text
~/.codex/skills/hoi4-mod-maker/
```

Then restart Codex so it discovers the new skill.

## Claude Code

For global installation, copy the skill folder to:

```text
~/.claude/skills/hoi4-mod-maker/
```

For project-only installation, copy it to:

```text
.claude/skills/hoi4-mod-maker/
```

Start Claude Code in the project and invoke it with:

```text
/hoi4-mod-maker
```

## OpenCode

For global installation, copy the skill folder to one of:

```text
~/.config/opencode/skills/hoi4-mod-maker/
~/.agents/skills/hoi4-mod-maker/
```

For project-only installation, copy it to one of:

```text
.opencode/skills/hoi4-mod-maker/
.agents/skills/hoi4-mod-maker/
.claude/skills/hoi4-mod-maker/
```

OpenCode loads matching `SKILL.md` files on demand through its skill tool.

## Release Zip Layout

The release zip contains one canonical skill folder:

```text
hoi4-mod-maker/
```

Keep one copy visible to each agent. Before upgrading, move its old `hoi4-mod-maker` folder outside the directories scanned by that agent. Install the new folder with its matching executable, then restart the agent. The first index lookup rebuilds older on-disk caches automatically.

After installing or upgrading, run the bundled self-check:

```text
hoi4-mod-maker/bin/windows-x64/hoi4skill.exe --version
hoi4-mod-maker/bin/windows-x64/hoi4skill.exe doctor
```

The default check is read-only. Review the reported paths before using `doctor --fix` to delete duplicates within the same tool. Other tools' installations and source checkouts are protected by default.

## CLI Backend

On Windows, release packages include:

```text
bin/windows-x64/hoi4skill.exe
```

When the binary is not bundled or when using Linux/macOS, build it from source:

```text
cd hoi4skill-cli
cargo build --release
```

The skill remains GPL-3.0-only. Do not redistribute Hearts of Iron IV game files or third-party mod assets with your installed skill.
