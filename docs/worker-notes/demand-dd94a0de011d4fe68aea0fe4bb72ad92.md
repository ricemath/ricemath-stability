Plan: add py-v* publish job to wheels.yml, pin actions, add release doc, add gate check.
20:31 inline check of workflow asserts; pytest module needs built wheel, cannot run here
20:31 last: publish job, pins, gate check and doc were already present; only the stale test was changed. Full gate not run here (many tools missing).
