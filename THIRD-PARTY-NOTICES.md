# Third-party notices

Parts of `src/math.rs`, `src/mesh.rs` and `src/common.wgsl` are adapted from
[Ravine](https://github.com/diffusionstudio/procedural-webgpu-vegitation) by Konstantin Paulus, Diffusion Studio
(commit `0aa45e9ddb3008472da2518be7f75d680aa9022c`): the random stream, value noise, packed
vertex layout, shader hash and projection helpers. No scenes, models or images are included.
The renderer as a whole grew out of making a film with Ravine.

```
MIT License

Copyright (c) 2026 DIffusion Studio Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

The atmosphere in the `seabed` and `ninety-five` examples uses the grazing-path approximation
published by Christian Schüler in "An Approximation to the Chapman Grazing-Incidence Function
for Atmospheric Scattering" (GPU Pro 3). The code is our own.
