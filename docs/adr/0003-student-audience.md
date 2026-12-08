# 0003. Focus on university students min-maxing study and sleep

- Status: Accepted
- Date: 2026-12-08

## Context

A general "focus app" competes with many tools. Students cramming for exams
have a sharper problem: limited hours, high stakes, and a strong pull toward
sacrificing sleep, which the evidence says backfires for learning.

## Decision

- Audience: university students who are short on time.
- Study modes replace generic goals: Study day, Exam prep, Problem sets, Essay writing.
- Sleep is a first-class output: a nightly **study cutoff**, exam-eve wake
  planning, and spaced **review days** before exams.
- Tone: supportive co-worker, no guilt.

## Consequences

- Engine adds `study.rs` (cutoff, day plan, review days) and a `Sleep` break.
- Onboarding needs exam dates and wake time early (roadmap v0.2–0.3).
- Some professional features (meetings, billable time) are deprioritised.

## Alternatives considered

- General knowledge-worker focus app: larger market, weaker differentiation.
