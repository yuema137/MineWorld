from pathlib import Path

import pytest
from test_scale_parts import _plan
from test_scale_parts import test_a_chain_of_parts_gives_the_memory_of_one_pass as chain


@pytest.mark.scale_probe
def test_three_hundred_days(tmp_path: Path) -> None:
    chain("cafe", _plan(300, 7, (3, 4, 1, 4)), tmp_path)
