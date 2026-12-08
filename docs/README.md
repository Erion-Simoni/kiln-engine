# Kiln Engine

Kiln is a native editor and runtime for authoring and exporting games. The current
engine supports small 2D games; production acceptance and broader 2D tools remain
in progress. The 3D preview is scaffolding for future integrated 3D work.

For code, samples and documentation navigation, see [Repository Guide](REPOSITORY_GUIDE.md).

Start with [Getting Started](GETTING_STARTED.md), then follow the
[Tutorial](TUTORIAL.md). See [Engine Overview](ENGINE_OVERVIEW.md) for the engine
structure and [API Reference](API_REFERENCE.md) for supported APIs.

The [Engine Completion Plan](ENGINE_COMPLETION_PLAN.md) is the authoritative
roadmap for remaining 2D, 3D, production and platform work. Historical plans and
checked milestones retain their evidence; current acceptance follows that plan.

The [December review assessment](REVIEW_2026_12_08.md) records source-checked
findings and their plan ownership. [Session workflow](SESSION_WORKFLOW.md) defines
larger connected batches and persistent blocker limits. Contributors can start
with [CONTRIBUTING](../CONTRIBUTING.md) and the [unreleased changelog](../CHANGELOG.md).
For packed data validation, atomic writing and streaming limits, see
[Archives](ARCHIVES.md).

For packaging and target limitations, read [Portable Editor](PORTABLE_EDITOR.md),
[Windows Portable](WINDOWS_PORTABLE.md) and [Physical Device Testing](PHYSICAL_DEVICE_TEST.md).

For saved 2D collider editing and the current A08 sample, see
[Capsule and Convex Polygon Colliders](COLLIDER_SHAPES_2D.md).
For scripted kinematic slopes, stairs, ground snap and wall checks, see
[Character Movement](CHARACTER_MOVEMENT_2D.md).
For saved jump assistance and an interactive example, see
[Platformer Jumps](PLATFORMER_JUMPS_2D.md).
For moving supports and one-way character surfaces, see
[Moving Platforms](MOVING_PLATFORMS_2D.md).
For the combined stair/slope, platform, trigger-removal and joint example, see
[Physics Course](PHYSICS_COURSE_2D.md).
For creating and tuning a collision controller in the Inspector, see
[Platformer Controller Authoring](PLATFORMER_AUTHORING_2D.md).
For fast projectiles, CCD target tiers and the fixed-step speed bound, see
[Continuous Collision Detection](CONTINUOUS_COLLISION_2D.md).
For thin triggers crossed within one fixed tick, see
[Fast Sensor Crossings](SWEPT_SENSORS_2D.md).
For upright characters carried by solid rotating supports, see
[Rotating Platforms](ROTATING_PLATFORMS_2D.md).
For saving inside triggers without repeated enter callbacks, see
[Contact Save Continuity](CONTACT_SAVE_2D.md).
