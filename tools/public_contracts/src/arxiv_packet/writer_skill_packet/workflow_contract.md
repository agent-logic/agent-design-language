# Bounded arXiv Paper Writer Workflow Contract

This packet records the D9 manuscript workflow boundary for v0.89.1.

## Boundary Truth

The bounded `arxiv-paper-writer` contract is owned by WP-08 issue #1929. This
demo is packet-only: it proves the manuscript workflow shape and keeps WP-13
publication follow-through separate from the writer-skill contract.

## Role Order

1. source_curator
2. outline_architect
3. manuscript_drafter
4. claim_auditor
5. review_coordinator

## Review Gates

- source packet exists for each paper
- section order is declared before drafting
- claim boundaries are explicit
- review-ready packet is distinguished from final arXiv submission
- post-milestone cleanup is recorded rather than hidden

## WP-13 Integration

WP-13 consumes the source packets and manuscript status records from this
packet while preserving claim discipline, human review gates, and the
no-submission boundary.
