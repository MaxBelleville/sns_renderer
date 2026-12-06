# sns_renderer

Reusable deferred-rendering core for Bevy applications.

The crate is being established as the shared home for G-buffer targets and
contracts, deferred scene-mesh rendering, lighting, post-processing, shadow
infrastructure, and generic rendering shaders. Application-specific geometry
and data adapters (including the sticks-and-stones BrickHub renderer) remain
outside this crate and contribute through its Bevy render integration points.

The initial crate scaffold does not yet expose the renderer API; that extraction
is the next implementation step.
