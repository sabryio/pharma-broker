# The Postgres lane, waiting for a token that can add it

`postgres-lane.yml` is the GitHub Actions workflow that runs the three engine-dependent cases on
Postgres - the engine the app ships on, rather than the SQLite the suite uses because it needs a
throwaway database per test.

It is **not** in `.github/workflows/` because pushing a workflow file needs a personal access token
with the `workflow` scope, and the token available to this repository does not have it. GitHub's
answer, verbatim:

    ! [remote rejected] develop -> develop (refusing to allow a Personal Access Token to create or
      update workflow `.github/workflows/postgres.yml` without `workflow` scope)

To install it, either give a token that scope and push, or move the file by hand:

    mkdir -p .github/workflows
    git mv docs/ci/postgres-lane.yml .github/workflows/postgres.yml
    git commit -m "ci: run the engine-dependent cases on Postgres, where the app ships"
    git push

Then prove the lane: break one of the three cases in a way only Postgres would catch, push, watch it
go red, fix it, push again. A lane nobody has seen fail is the same evidence as an assertion nobody
has seen fail.

The harness reads `TEST_DATABASE_URL` and falls back to SQLite when it is unset (`server/src/testing.rs`),
so the same suite runs either way and no case has to know which engine it is on.
