import pytest
import gramrs


def test_sum_as_string():
    assert gramrs.sum_as_string(1, 1) == "2"
