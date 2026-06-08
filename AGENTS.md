# AGENTS.md — COSMIC Gesture Manager

This file defines critical protocols and references for agentic workflows in this repository.

## Documentation References

Refer to the primary project documents for requirements and technical details:
- [PRD.md](file:///home/guid/projects/gesture_applet/jestyur/PRD.md) — Product requirements and system topology
- [spec.md](file:///home/guid/projects/gesture_applet/jestyur/spec.md) — Technical specification and data models
- [UX.md](file:///home/guid/projects/gesture_applet/jestyur/UX.md) — User journey flows and wireframes
- [implementation_plan.md](file:///home/guid/projects/gesture_applet/jestyur/implementation_plan.md) — Phased implementation roadmap

---

## Critical Agent Protocols

### 1. Dev Logbook — Mandatory After Every Change

Any time a code or architecture change is made to this repository, the agent **MUST** immediately run the logging script to record the modification in `LOGBOOK.md`. Do not wait to be asked.

```bash
bash .skills/dev-logbook/scripts/log.sh "<Title>" "<Brief summary of why and what was changed>"
```

### 2. Planning Sessions — Invoke Grill-Me on Ambiguity

During planning sessions, if requirements are not 100% clear, the agent **MUST** invoke the `grill-me` skill (`skills/productivity/grill-me/SKILL.md`) to resolve ambiguities with the user. Ask questions one at a time and do not proceed with planning until shared understanding is reached.