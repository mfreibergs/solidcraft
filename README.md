# Two bores in a step

This synthetic part is one 60 × 40 × 30 mm block. A step leaves a corner at x = 25, z = 12. Two 30° bores of diameter 6 mm split the straight inside edge into three. Both inputs request an exact R1.5 fillet with tangent chaining off.

Run with SolidCraft CLI on the parent and on the branch. Keep each build's outputs separate.

```sh
solidcraft-cli run middle.json --validation each_feature --param-check strict --results --save middle.sc --out middle.step
solidcraft-cli run outer.json --validation each_feature --param-check strict --results --save outer.sc --out outer.step
solidcraft-cli snapshot middle.sc --no-grid --no-axes --width 1344 --height 552 --quality ultra --body 'Body:color=#468ed0' --camera '{"target":[25,20,12],"yaw":-1.30,"pitch":0.62,"distance":26,"fov":0}' --out middle.png
```

The last command in each JSON input asks which points lie in the material. The first three points are just inside a full R1.5 round at y = 5, 20 and 35. The other three are above the expected fillet and should always be outside.

| Input | Requested spans | Parent at cabc98e0fe | With the change |
| --- | --- | --- | --- |
| middle.json | Middle | inside, inside, inside | outside, inside, outside |
| outer.json | Both ends | Refused | inside, outside, inside |

The snapshots use the same camera. The two middle-only renders are [before](before.png) and [after](after.png). [Outer spans only](outside.png) shows the complementary selection.
