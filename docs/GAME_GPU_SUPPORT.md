# Game GPU Support

## Policy

The Game Center must work without hardware-specific GPU code. Desktop UI and
launcher development may use software rendering. Real hardware game testing
requires a working Mesa-accelerated graphics path.

## Rendering levels

- Software rendering is acceptable for UI development and screenshot tests.
- OpenGL ES acceleration is required for the first real-device emulator test.
- Vulkan is optional and must not be required by the first milestone.
- An emulator must be hidden or marked unsupported when the device cannot meet
  its graphics requirements.

## Device capability data

Game support should eventually consume device capability data such as:

```json
{
  "gpu_driver": "freedreno",
  "gles": true,
  "vulkan": false,
  "ram_mb": 1024,
  "arch": "aarch64"
}
```

This is descriptive data. It does not replace the kernel device tree or Mesa
configuration.

## Hardware validation

On a test device, check at least:

```sh
ls -l /dev/dri/
dmesg | grep -Ei 'drm|gpu|adreno|freedreno|panfrost'
eglinfo
```

A device should not be advertised as game-accelerated until it has a render
node, a working GLES context, and a real emulator smoke test.

## Driver scope

GPU kernel or device-tree work is a separate task. It may involve DRM, clocks,
power management, IOMMU, firmware, or memory carveouts. Do not mix that work
into the first Game Center milestone.
