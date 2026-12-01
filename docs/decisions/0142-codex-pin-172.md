# 0142 — Preserve paid evidence across the Codex 0.172.0 pin change

- **Status:** proposed
- **Date:** 2026-12-01
- **Scope:** Part of #404. [Specification](../../specs/codex-pin-172/spec.md)

The operator selected codex-cli 0.172.0 on 2026-12-01. The dated addendum to [0137](0137-paid-baseline.md) records the launch ruling and observed installation. A retained 0.166.0 profile already identifies a specific version, executable binding and tool surface. Reinterpreting it would change the meaning of committed measurements.

Reserve the 0.166.0 direct and via-brokkr names for reading evidence produced under their original contract. Validate the original CLI identity, surface and any required digest-bound usage companion before consuming the measurement. Continue to require the same product identity on resume. New launches admit only the 0.172.0 Codex pair. Keep the existing evidence schemas and the eligibility rules of earlier generations.

This costs two historical profile values and regression fixtures that distinguish read eligibility from launch approval. It preserves comparable measurements without rewriting retained bytes.
