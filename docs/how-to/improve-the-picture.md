# Improve the picture on a computer

Each round makes one part of the picture better, and ends in one small pull request.

1. **Look.** Run `just look`. It takes the same 8 scenes on `low`, `medium` and `high`, and saves them in
   `target/look/here`. On a computer with a graphics card, a picture takes less than a minute.
   It ends with an error when the game reports one: a broken shader leaves its effect out without a sign in
   the picture.
2. **Pick.** Find the weakest thing in these pictures. Compare it with the column "Missing" of
   [the picture on a computer](../reference/pc-graphics.md). Prefer what also helps `low`, but `low` has no
   time to spare: there, a new effect needs a saving that pays for it.
3. **Change** that one thing.
4. **Compare.** Keep the old pictures, and take the new ones beside them:

   ```
   just look --out target/look/before --branch main
   just look --against target/look/before
   ```

   Open `target/look/here/compare.html`. `--only rain,market-night` and `--tier low` take fewer pictures.
5. **Measure** the frame time before and after, on a real graphics card:

   ```
   just bench --tier low --riders 8 --crossings 12 --size 1920x1080 --seconds 60
   ```

   [Measure frame times](measure-frame-times.md) says how to compare two runs. A change that breaks
   [a budget](../reference/budgets.md) does not merge.
6. **Show** the maintainer the pictures. They decide about the look.
7. **Write down** what changed in [the table](../reference/pc-graphics.md), and what the next round could take.
