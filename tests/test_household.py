"""Check the compressed, numeric household record without a browser."""
import json
import unittest

from check_household import generate


class Household(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        html = generate()
        body = html.split('<script id="story" type="application/json">', 1)[1].split('</script>', 1)[0]
        _, prices, square, strip, all_buy = json.loads(body)
        if prices != [4500, 325, 6300]:
            raise AssertionError("Fixture prices changed")
        cls.cases = [(square, all_buy[0]), (strip, all_buy[1])]

    def test_reconstruct_every_exported_balance(self):
        for histories, all_buy in self.cases:
            self.assertEqual(len(histories), 4)
            self.assertEqual(len(all_buy), 250)
            self.assertEqual(sum(row[1] for row in all_buy), 2100)
            for path, town in enumerate(histories):
                self.assertEqual(len(town), 250)
                shifts = 0
                for h, replacement in enumerate(town):
                    original = histories[0][h]
                    _, start, _, a, b, _ = original[0]
                    # Some residents have eaten before the 06:45 opening.
                    opening = start + 325 * (a[19] + b[19])
                    rows = original if replacement is None else replacement
                    previous = 404
                    for t, cash, _, x, y, bike in rows:
                        self.assertLess(previous, t)
                        self.assertEqual(bike, int(h == 130 and path >= 2))
                        paid = x[15] + y[15]
                        meals = x[19] + y[19]
                        self.assertEqual(cash, opening + 6300 * paid - 325 * meals - 4500 * bike)
                        previous = t
                    self.assertEqual(previous, 10080)
                    shifts += paid
                    if path == 0:
                        balance, wages, food, _, _ = all_buy[h]
                        self.assertEqual(balance, opening + 6300 * wages - 325 * food - 4500)
                self.assertEqual(shifts, 2100)

    def test_each_wage_arrow_has_one_sender_and_one_recipient_at_the_same_job(self):
        for histories, _ in self.cases:
            for order in (0, 1):
                changes = {}
                for h, original in enumerate(histories[0]):
                    walk = histories[order][h] or original
                    bike = histories[order + 2][h] or original
                    previous = [0, 0]
                    for day in range(1, 8):
                        w, b = [next(r for r in reversed(rows) if r[0] <= day * 1440)
                                for rows in (walk, bike)]
                        for i in (0, 1):
                            a, z = w[3 + i], b[3 + i]
                            self.assertEqual(a[17], z[17])
                            diff = z[15] - a[15]
                            if diff != previous[i]:
                                changes.setdefault((day, a[17]), []).append(diff - previous[i])
                            previous[i] = diff
                self.assertTrue(changes)
                for event, changes_in_pay in changes.items():
                    self.assertEqual(sorted(changes_in_pay), [-1, 1], event)

    def test_universal_purchase_controls_are_distinct_from_one_purchase(self):
        for (histories, all_buy), richer, fewer in zip(self.cases, [76, 82], [71, 88]):
            walking = [rows[-1] for rows in histories[0]]
            self.assertEqual(sum(a[0] > w[1] for a, w in zip(all_buy, walking)), richer)
            self.assertEqual(sum(a[1] < w[3][15] + w[4][15]
                                 for a, w in zip(all_buy, walking)), fewer)
            self.assertEqual(sum(a[0] - w[1] for a, w in zip(all_buy, walking)), -1124675)
            self.assertIsNone(histories[2][71])
            self.assertEqual(all_buy[71], [63531, 10, 27, 12, 52])
            self.assertEqual(walking[71][3][19] + walking[71][4][19], 28)
