"""Run with python3 -m unittest discover -s play/tests."""
import importlib.util
from pathlib import Path
import unittest


spec = importlib.util.spec_from_file_location("week_reader", Path(__file__).resolve().parents[1] / "replay.py")
if spec is None or spec.loader is None:
    raise ImportError("Unable to load the local replay reader")
reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reader)


def replay(turns):
    return reader.commands(dict(version=1, home=130, seed=20261205, town=0, turns=turns))


class TurnFile(unittest.TestCase):
    def test_plain(self):
        self.assertEqual(replay([]), ["island", "20261205", "130"])

    def test_compound_order(self):
        self.assertEqual(replay([[[4, 0], [1, 1]], [[1, 84]], [[2, 0]]])[3:],
                         ["4.0", "1.1", "1.84", "2.0"])

    def test_invalid_moves(self):
        for turns in ([[[1, 0]]], [[[3, 1]]], [[[1, 85]]], [[[1, -1]]], [[[1, True]]],
                      [[[2, 0], [1, 1]]], [[[9, 1]]], [[1, 1]], [1], [[]]):
            with self.assertRaises(ValueError):
                replay(turns)
        with self.assertRaises(ValueError):
            replay([[[1, 1]]] * 1601)


if __name__ == "__main__":
    unittest.main()
