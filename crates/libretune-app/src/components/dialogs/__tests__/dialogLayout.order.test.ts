import { describe, it, expect } from 'vitest';
import { organizeComponents } from '../dialogLayout';
import type { DialogComponent } from '../types';

const P = (name: string, position?: string) =>
  ({ type: 'Panel', name, position } as unknown as DialogComponent);

describe('organizeComponents keeps INI order (HaniCore fork)', () => {
  it('a South panel after a West one is drawn after it', () => {
    const rows = organizeComponents([P('graph', 'Center'), P('settings', 'West'), P('dfco', 'South')]);
    const order = rows.flatMap((r) => [...r.unpositioned, ...r.west, ...r.east].map((c) => c.name));
    expect(order).toEqual(['graph', 'settings', 'dfco']);
  });
  it('West + East stay side by side in one row', () => {
    const rows = organizeComponents([P('a', 'West'), P('b', 'East')]);
    expect(rows).toHaveLength(1);
    expect(rows[0].west[0].name).toBe('a');
    expect(rows[0].east[0].name).toBe('b');
  });
});
