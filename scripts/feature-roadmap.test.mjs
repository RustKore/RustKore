import { readFileSync } from 'node:fs';
import test from 'node:test';
import assert from 'node:assert/strict';

const catalog = JSON.parse(readFileSync(new URL('../docs/feature-roadmap.json', import.meta.url), 'utf8'));
const markdown = readFileSync(new URL('../docs/feature-roadmap.md', import.meta.url), 'utf8');

test('Markdown projects every feature once with its catalog milestone and requirement', () => {
  const milestones = new Map(catalog.milestones.map(m => [m.name, m.id]));
  const features = new Map(catalog.features.map(f => [f.id, f]));
  assert.equal(features.size, catalog.features.length);
  const seen = new Set();
  let milestone;
  for (const line of markdown.split('\n')) {
    const heading = line.match(/^\*\*(.+)\*\*$/);
    if (heading && milestones.has(heading[1])) milestone = milestones.get(heading[1]);
    const feature = line.match(/^- \*\*`([^`]+)`.*?\*\* \((required|optional)\)/);
    if (!feature) continue;
    const [, id, requirement] = feature;
    assert.ok(features.has(id), 'Unknown feature: ' + id);
    assert.ok(!seen.has(id), 'Duplicate feature: ' + id);
    seen.add(id);
    assert.equal(features.get(id).milestoneId, milestone, id);
    assert.equal(features.get(id).required, requirement === 'required', id);
  }
  assert.equal(seen.size, features.size);
});

test('party-dependent capabilities do not gate MVP milestones', () => {
  const features = new Map(catalog.features.map(f => [f.id, f]));
  const mvp = new Set(['foundation', 'prototype', 'alpha', 'beta']);
  for (const id of ['social.party', 'skills.party-skills', 'combat.tank-mode']) {
    const feature = features.get(id);
    assert.ok(feature, id);
    assert.ok(!feature.required || !mvp.has(feature.milestoneId), id);
  }
  for (const feature of catalog.features.filter(f => f.required && mvp.has(f.milestoneId))) {
    assert.doesNotMatch([feature.title, feature.description, ...feature.acceptanceCriteria].join(' '),
      /\bparty\b|\bguild\b/i, feature.id);
  }
});
