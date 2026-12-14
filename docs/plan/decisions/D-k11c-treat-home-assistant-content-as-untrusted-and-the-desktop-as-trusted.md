---
id: D-k11c
title: Treat Home Assistant content as untrusted and the local desktop session as trusted
status: accepted
date: 2026-12-14
decided_by: human
supersedes: []
superseded_by: []
related: [D-y8sf, D-54ub, D-acj0, D-33wz, D-s9kx]
---

# D-k11c: Treat Home Assistant content as untrusted and the local desktop session as trusted

## Context

The threat model decides which mitigations are mandatory.
Home Assistant content comes from integrations, automations and other users of the instance, and travels over the network.
The local session (other processes of the same user, the keyring) already has full access to the user's files and keyring.

## Options

### Untrusted Home Assistant content and network; trusted local session (chosen)

- Pro: matches what a desktop app can actually defend; focuses effort on the network boundary and on content shown or acted upon.
- Con: malware running as the user is out of scope.

### Also defend against other processes in the user's session

- Pro: limits damage from local malware.
- Con: largely impossible for a desktop app (same keyring, same files); would add complexity without real protection.

## Decision

Everything Home Assistant or the network sends is untrusted: shown as plain text with capped lengths, never executed, and checked against allowlists before it influences a service call.
The local desktop session is trusted, but the app still keeps its local surfaces small (D-33wz, a 0600 config, URL-keyed secrets) as defence in depth.
Confirmed by the user on 2026-12-14.

## Consequences

- `docs/plan/security.md` lists the resulting threats and controls.
- Revisit if hassdash4linux gains a network-reachable or multi-user component.
