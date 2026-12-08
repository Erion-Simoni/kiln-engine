# Save while inside a trigger

Open `kiln.toml` in matching **v25** tools. The orange body enters the blue sensor
and stops inside. The live marker turns green after exactly one enter callback
on each body and in the root query.

Press **F5** to save, then **F9** to load. Staying inside must not repeat enter.
Press **Right** to leave: each body and the root query receive one exit. Saving
and loading after leaving retains those counts. The marker returns red if extra
events or bad ordering are observed. Stop/Play starts a fresh course.

New saves preserve logical collision pairs using stable IDs, without solver
handles or contact caches. Missing history in old saves defaults empty; past
callbacks cannot be reconstructed. General dynamic pose and hardware acceptance
remain separate from this contact-continuity check.
