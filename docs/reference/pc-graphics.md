# The picture on a computer

What each technique does today on the three tiers of a computer with a graphics card, and what is still
missing. Update the line in the pull request that changes it.
[How to improve the picture](../how-to/improve-the-picture.md) says how the next line is picked.
[Quality](quality.md) has the numbers of each level, and says what weaker computers draw.

| Technique | `low` | `medium` | `high` | Missing |
|---|---|---|---|---|
| Models from Blender | Plain copies | Plain models | Detailed buildings, people, vehicles and bikes | The quarry has old models |
| Colour, roughness and metal of each material (PBR) | A number for each material | The same | The same, and more shine on the bike | 29 of 1,209 model files have a picture of the roughness |
| Relief (normal maps) | Walls, roofs and ground, from photos | The same | The same, with a shade between the grains | No model file has a normal map: the detailed models paint their relief into the colour. A relief made from these pictures was tried in January 2027, and hardly showed |
| Many copies in one draw (instancing) | The engine joins equal models. Plants, stones and drops are joined meshes | The same | The same | Nothing known |
| Clouds with volume | 8 steps | 14 steps. Their shade moves over the street | 24 steps, and the same shade | The shade has the speed of the clouds, but not their shapes |
| Shadows | A soft shade of everything that stands. Sharp ones up to 25 m under a strong sun | Sharp ones on every dry day, up to 50 m | Sharp ones on every dry day, up to 150 m | Lamps throw no shadows |
| Light that comes back from things (global illumination) | One colour from the ground | The same | The same | A red wall gives no red light to what stands beside it |
| Soft shade where things meet | None | Quick | Whole | Nothing known |
| Reflections | Water mirrors the street, with simple copies. Smooth things mirror a painted picture | Water and smooth things mirror the street | The same | A wet road mirrors only the sky outside its puddles |
| Particles | 250 splashes and clouds of dust | 400 | 600 | Smoke and dust take no light from lamps |
| Bright things that shine over their edges (bloom) | None | Yes | Yes | Nothing known |

Reflections come from a second drawing of the street, not from the finished picture (screen space reflection).
So a puddle also shows what the camera itself does not see, such as the underside of a roof.

`low` must run on weak computers. An effect that costs time comes to `low` only together with a saving that
pays for it.
