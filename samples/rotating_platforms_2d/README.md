# Rotating solid platforms

Open `kiln.toml` in matching **v25** tools. Orange and blue probes demonstrate
positive/negative support rotation, upright riders and jump detachment. The marker
turns green only after those automatic probes pass. The yellow capsule is yours:
arrows move and Space jumps. Stop/Play restarts the course. Steepening supports
eventually exceed the walkable slope and riders fall to the solid floor.

Author **Physics → Angular velocity** on a solid Kinematic support. The character's
Platformer Controller **Carry moving platforms** checkbox enables carrying.
Characters remain upright; carrying follows bounded collision-checked arc chords.
Obstruction detaches a rotating support until separation. Rapid/large-radius
motion that cannot satisfy the bounded arc margin is excluded from carrying.
Rotating one-way surfaces keep their horizontal-plane convention and are excluded
from angular carrying. Crushing/damage and full hardware acceptance remain open.
