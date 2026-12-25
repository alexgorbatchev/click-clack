"""Rebuild the checked-in mesh library from the parametric toys."""

from pathlib import Path

import boards  # noqa: F401
import wall  # noqa: F401 (includes games)
import wheel  # noqa: F401
import yard  # noqa: F401
from geometry import write
from kit import ball, group, mat, star

porcelain = mat("Porcelain", "FFFFFF", 0.04, 0.31, 0.34)
group("spark", lambda: star(0, 0, 0, 8, porcelain))
group("pearl", lambda: ball(0, 0, 0, 10, porcelain))
write(Path(__file__).resolve().parents[1] / "assets" / "toys.mesh")
