# Agent authority

## Source
Deferred from Gate 6 when the project owner narrowed that checkpoint to the
high-impact Workspace isolation foundation.

## Goal
Provide visible, capability-bounded, interruptible, auditable agent execution
with controlled secrets and egress plus a complete enforced off state.

## Approved scope
- Define agent identity, Workspace authority, secrets, egress, interruption,
  recovery, audit metadata, and the enforced off state.
- Start with remote API providers without granting ambient Workspace authority.

## Non-goals
- Making an agent necessary for ordinary work, administration, or recovery.
- Ambient shell, compositor, root, or cross-Workspace authority.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Preserve this work as a separate deferred gate.

## Remaining work
- [ ] Decide whether a future implementation uses a full Outpost-owned AI
  harness, an MCP-based architecture, or a deliberately bounded hybrid.
- [ ] Align the user model, capability contract, secret boundary, provider
  boundary, offline behavior, and hostile verification matrix.
- [ ] Implement and verify the approved model.

## Acceptance criteria
- Every agent action is attributable, visible, bounded, interruptible, and
  auditable without recording secrets or content unnecessarily.
- The off state performs no agent execution or provider communication.
- Denied, stale, tampered, offline, and revoked authority fails closed.

## Verification plan
- Capability and off-state suites -> no undeclared action or egress occurs.
- Interruption/restart tests -> no action silently survives its authority.
- Human QEMU review -> execution and authority are understandable.

## Evidence
- Not run; the gate is deferred.

## Decisions and limitations
- Return condition: direct project-owner reactivation after the core isolation
  boundary is accepted and the full agent authority model is aligned.
- The project owner rejected and reverted the prior Gate 6.2 implementation on
  2026-12-14. Its architecture, provider/runtime design, tools, application
  integration, and UI/UX are not an approved foundation for future work.
- A replacement gate requires fresh discovery, architecture alignment,
  observable UX flows, and an approved checkpoint map before implementation.
- Reactivation must compare a full Outpost-owned AI harness with MCP before
  choosing an architecture. The decision must state who owns model/provider
  lifecycle, conversation state, tool discovery, tool execution, approvals,
  credentials, streaming, cancellation, and audit. It must also decide whether
  Outpost consumes MCP tools, exposes Workspace/application tools through MCP,
  or does both. A hybrid is acceptable only when its trust and process
  boundaries are simpler and more testable than either single approach.
- The comparison must preserve Workspace isolation, an enforced off state,
  provider independence, visible authority, and useful non-AI operation. MCP
  is not treated as an approval or security boundary by itself.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: authority model; provider boundary; UX; hostile evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human security
and product checkpoint.
