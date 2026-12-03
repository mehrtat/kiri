#!/usr/bin/env bash
# Takes upstream's new commits into this fork without losing the fork's changes.
#
# Never touches develop directly. Each run:
#   1. an open sync PR (label upstream-sync) is merged once every check on it has passed
#      (a mac-build that never got a runner is retried; anything else red leaves the PR for a person);
#   2. otherwise, if upstream has commits the fork lacks, they are merged into a new
#      feature/sync-upstream-<date> branch made from the fork's develop, pushed, and a PR is opened,
#      so the fork's own CI judges the result;
#   3. a merge that conflicts is not forced: one issue lists the files and nothing is pushed.
#
# Needs: git, gh (logged in, allowed to push to the fork). The remotes: `origin` is upstream (only
# fetched from, never pushed to); `fork` is this repository.
#   scripts/sync-upstream.sh            # run it (a systemd timer does: contrib/linux/upstream-sync.*)
#   DRY_RUN=1 scripts/sync-upstream.sh  # say what it would do
set -euo pipefail

UP_REMOTE=${UP_REMOTE:-origin}
UP_BRANCH=${UP_BRANCH:-main}
FORK=${FORK:-fork}
BASE=${BASE:-develop}
LABEL=upstream-sync
DRY=${DRY_RUN:-}
repo=$(git rev-parse --show-toplevel)
cd "$repo"
slug=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
say() { printf '%s\n' "$*"; }
run() { if [ -n "$DRY" ]; then say "[dry] $*"; else "$@"; fi; }

git fetch -q "$UP_REMOTE" "$UP_BRANCH"
git fetch -q "$FORK"

# 1. A sync PR that is open: merge it when its checks are green.
pr=$(gh pr list -R "$slug" --label "$LABEL" --state open --json number --jq '.[0].number // empty')
if [ -n "$pr" ]; then
  checks=$(gh pr checks "$pr" -R "$slug" 2>/dev/null || true)
  # CodeQL reports alerts on the lines a merge touches, not defects of the merge itself.
  verdicts=$(printf '%s\n' "$checks" | awk -F'\t' '$1!="CodeQL" && $1!~/^Analyze/ {print $1"\t"$2}')
  if printf '%s\n' "$verdicts" | grep -q -P '\t(pending|queued|in_progress)$'; then
    say "PR #$pr: checks still running"; exit 0
  fi
  if printf '%s\n' "$verdicts" | grep -q -P '\tfail$'; then
    failed=$(printf '%s\n' "$verdicts" | awk -F'\t' '$2=="fail"{print $1}' | tr '\n' ' ')
    if [ "$failed" = "mac-build " ] && [ ! -e "$repo/.git/sync-rerun-$pr" ]; then
      # A Mac runner that was never given: ask for it once more.
      run touch "$repo/.git/sync-rerun-$pr"
      run gh run rerun "$(gh pr checks "$pr" -R "$slug" --json link,name --jq '.[]|select(.name=="mac-build").link' | grep -o 'runs/[0-9]*' | cut -d/ -f2)" -R "$slug" --failed || true
      say "PR #$pr: mac-build run again"; exit 0
    fi
    say "PR #$pr: needs a person, red checks: $failed"; exit 0
  fi
  say "PR #$pr: all checks passed, merging"
  run gh pr merge "$pr" -R "$slug" --merge --delete-branch
  # The root checkout stays on develop; bring it level.
  if [ -z "$DRY" ] && [ "$(git branch --show-current)" = "$BASE" ]; then git merge -q --ff-only "$FORK/$BASE" || true; fi
  exit 0
fi

# 2. Is upstream ahead?
if git merge-base --is-ancestor "$UP_REMOTE/$UP_BRANCH" "$FORK/$BASE"; then say "up to date with $UP_REMOTE/$UP_BRANCH"; exit 0; fi
n=$(git rev-list --count "$FORK/$BASE..$UP_REMOTE/$UP_BRANCH")
branch="feature/sync-upstream-$(date +%m%d-%H%M%S)"
wt="$repo/.claude/worktrees/$(basename "$branch")"
say "upstream has $n new commits: merging into $branch"
[ -n "$DRY" ] && exit 0
git worktree add -q -b "$branch" "$wt" "$FORK/$BASE"
cleanup() { git worktree remove --force "$wt" 2>/dev/null || true; git branch -D "$branch" >/dev/null 2>&1 || true; }
if ! git -C "$wt" merge --no-edit -m "Merge upstream $UP_BRANCH ($n commits) into the fork" "$UP_REMOTE/$UP_BRANCH" >/dev/null 2>&1; then
  files=$(git -C "$wt" diff --name-only --diff-filter=U | sed 's/^/- /')
  git -C "$wt" merge --abort || true
  cleanup
  if [ -z "$(gh issue list -R "$slug" --label "$LABEL" --state open --json number --jq '.[0].number // empty')" ]; then
    gh label create "$LABEL" -R "$slug" --color 0e8a16 --description "Upstream sync" >/dev/null 2>&1 || true
    gh issue create -R "$slug" --label "$LABEL" --title "Upstream sync: $n commits conflict with the fork" \
      --body "Merging $UP_REMOTE/$UP_BRANCH into $BASE conflicts in:

$files

Nothing was pushed. Merge by hand on a feature branch, keeping the fork's changes (Piri name, update feeds, MCP)." >/dev/null
  fi
  say "conflict: issue opened, nothing pushed"; exit 1
fi
git push -q "$FORK" "$branch"
gh label create "$LABEL" -R "$slug" --color 0e8a16 --description "Upstream sync" >/dev/null 2>&1 || true
gh pr create -R "$slug" --base "$BASE" --head "$branch" --label "$LABEL" --label page-read \
  --title "chore(sync): upstream $UP_BRANCH, $n commits" \
  --body "Upstream's new commits, merged without conflicts into the fork's $BASE. The fork's CI decides: scripts/sync-upstream.sh merges this PR when every check but CodeQL has passed, and leaves it for a person when one is red." >/dev/null
git worktree remove --force "$wt"
git branch -D "$branch" >/dev/null   # the PR keeps it on the fork
say "opened a PR for $branch"
