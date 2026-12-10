import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { correct, isqrt, prepare, valid, zoneAt } from './correct.ts'

// Readings worked out by the plugin's own C code (psp/tests/test_core.c writes this file).
const vectors = readFileSync(new URL('../../psp/tests/vectors.txt', import.meta.url), 'utf8')

test('the preview corrects every reading exactly as the plugin does', () => {
  let map = prepare(null)
  let checked = 0
  let sets = 0
  for (const line of vectors.split('\n').filter((l) => l.trim() !== '')) {
    const n = line.split(' ')
    // `settings`: format 1, one round dead zone; `settings2`: format 2, with a rest area each way.
    if (n[0] === 'settings' || n[0] === 'settings2') {
      const [centerX, centerY, minX, maxX, minY, maxY, deadzone, strength, reach, ...zone] = n.slice(1).map(Number)
      const format = n[0] === 'settings' ? 1 : 2
      const measured = { format, centerX, centerY, minX, maxX, minY, maxY, zone: format === 1 ? [] : zone, deadzone, strength, reach }
      assert.ok(valid(measured), line)
      map = prepare(measured)
      sets += 1
      continue
    }
    const [x, y, ox, oy, dead] = n.map(Number)
    const got = correct(map, x, y)
    assert.deepEqual([got.x, got.y, got.dead ? 1 : 0], [ox, oy, dead], `${x}, ${y} with ${JSON.stringify(map)}`)
    checked += 1
  }
  assert.ok(checked > 1000 && sets >= 6, `only ${checked} readings in ${sets} calibrations`)
})

test('the rest area depends on the direction', () => {
  const base = { format: 2, centerX: 132, centerY: 116, minX: 6, maxX: 251, minY: 2, maxY: 249, deadzone: 0, strength: 100, reach: 100 }
  const map = prepare({ ...base, zone: [10, 0, 20, 0, 10, 0, 10, 0] })
  assert.equal(zoneAt(map, 0, 2000), Math.trunc((20 * 4096 + 50) / 100))
  assert.equal(zoneAt(map, 2000, 2000), 0)
  assert.ok(correct(map, 132, 116 + 25).dead)
  assert.ok(!correct(map, 132 + 25, 116).dead)
  // Format 1: the same dead zone every way.
  const v1 = prepare({ ...base, format: 1, zone: [], deadzone: 9 })
  assert.deepEqual(v1.zone, Array(8).fill(Math.trunc(9 * 4096 / 100)))
})

test('without a calibration the stick is left as it is', () => {
  const map = prepare(null)
  assert.deepEqual(correct(map, 3, 250), { x: 3, y: 250, dead: false })
  const bad = { format: 1, centerX: 20, centerY: 128, minX: 0, maxX: 255, minY: 0, maxY: 255, zone: [], deadzone: 10, strength: 100, reach: 95 }
  assert.ok(!valid(bad))
  assert.equal(prepare(bad).active, false)
})

test('square roots', () => {
  for (const v of [0, 1, 2, 3, 4, 15, 16, 17, 4095, 4096, 16_777_216, 134_217_728]) assert.equal(isqrt(v), Math.floor(Math.sqrt(v)))
})
