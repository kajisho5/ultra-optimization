"""python3 make.py seed width height file: a random grid, 3 cells in 10 alive"""
import random, sys
seed, width, height = map(int, sys.argv[1:4])
dice = random.Random(seed)
with open(sys.argv[4], "w") as out:
    out.writelines("".join("#" if dice.random() < 0.3 else "." for _ in range(width)) + "\n" for _ in range(height))
