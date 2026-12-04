import { describe, expect, it } from 'vitest';
import { formatBytes, formatCount, formatDuration, formatTimestamp, shortenPath } from './format';

describe('formatBytes', () => {
  it('handles zero and invalid input', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(-1)).toBe('—');
    expect(formatBytes(Number.NaN)).toBe('—');
  });

  it('uses binary units with stable precision', () => {
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1024)).toBe('1 KB');
    expect(formatBytes(1536)).toBe('1.5 KB');
    expect(formatBytes(1024 * 1024)).toBe('1 MB');
  });
});

describe('formatCount', () => {
  it('groups thousands', () => {
    expect(formatCount(1234567)).toBe('1,234,567');
  });
});

describe('shortenPath', () => {
  it('keeps the tail of deep paths', () => {
    expect(shortenPath('src/core/analysis/tree-sitter/parser.ts', 2)).toBe(
      '…/tree-sitter/parser.ts',
    );
    expect(shortenPath('README.md')).toBe('README.md');
  });
});

describe('formatDuration', () => {
  it('formats milliseconds and seconds', () => {
    expect(formatDuration(0)).toBe('0 ms');
    expect(formatDuration(812)).toBe('812 ms');
    expect(formatDuration(2340)).toBe('2.34 s');
    expect(formatDuration(Number.NaN)).toBe('—');
  });
});

describe('formatTimestamp', () => {
  it('returns a readable value for valid timestamps', () => {
    expect(formatTimestamp('2026-12-02T00:00:00Z')).not.toBe('unknown');
    expect(formatTimestamp('not-a-date')).toBe('unknown');
  });
});
