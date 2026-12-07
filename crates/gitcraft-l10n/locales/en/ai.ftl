# AI commit messages, explanations and other AI helpers.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## ai.rs

ai-your-draft-changed-while-this-was =
    { "" }

    Your draft changed while this was generated.
ai-generated-commit-message = Generated commit message
ai-use-generated-message = Use generated message
ai-the-ai-size-limit-was-reached = The AI size limit was reached. GitCraft prepared a summary from the changed files.
ai-your-stash-title-changed-while-this =
    { $text }

    Your stash title changed while this was generated.
ai-generated-stash-title = Generated stash title
ai-use-generated-title = Use generated title
ai-generated-using-your-selected-ai-connection =
    { $text }

    Generated using your selected AI connection. Review the result before using it.
ai-create-commits-button =
    { $count ->
        [one] Create { $count } Commit
       *[other] Create { $count } Commits
    }
# $list is the proposed commits, one block each.
ai-create-commits-list =
    { $list }

    You can undo this with Undo.
ai-create-commits-title =
    { $count ->
        [one] Create { $count } commit?
       *[other] Create { $count } commits?
    }
ai-the-request-returned-no-error-details = The request returned no error details. Try again or test the connection in { core-ai-settings }.
ai-could-not-generate-a-commit-message = Could not generate a commit message. { $error }
ai-checking-which-files-to-share = Checking which files to share…
ai-send-and-continue = Send and continue
ai-send-these-untracked-files-to-ai = Send these untracked files to AI?
ai-writing-a-commit-message = Writing a commit message…
ai-naming-the-stash = Naming the stash…
ai-grouping-your-changes-into-commits = Grouping your changes into commits…
ai-review-commit-ai-context = Review commit AI context
ai-close = Close
ai-preset-name = Preset name
ai-instructions = Instructions
ai-ai-instruction-preset = AI instruction preset
ai-save-preset = Save Preset
ai-an-instruction-preset-already-has-that = An instruction preset already has that name for this feature.
ai-delete-preset = Delete Preset
ai-explain-again = Explain Again
ai-explain = Explain: { $summary }
ai-explaining-the-commit = Explaining the commit…
ai-what-changes = What { $branch } changes
ai-explaining = Explaining { $branch }…
ai-no-branch-to-compare-with = No branch to compare with
ai-commit-or-stash-your-working-changes = Commit or stash your working changes first, so only these commits are recomposed.
ai-recompose-commits-text =
    { $count ->
        [one] The newest commit on this branch is undone (its changes stay in the working folder) and composed again into new commits with AI. You can review the result before it is committed, and Undo brings the original commit back.
       *[other] The { $count } newest commits on this branch are undone (their changes stay in the working folder) and composed again into new commits with AI. You can review the result before it is committed, and Undo brings the original commits back.
    }
ai-recompose = Recompose
ai-recompose-commits-title =
    { $count ->
        [one] Recompose { $count } commit with AI?
       *[other] Recompose { $count } commits with AI?
    }
ai-explain-working-changes = Explain working changes
ai-explaining-the-working-changes = Explaining the working changes…
ai-merging-both-sides = Merging both sides…
ai-writing-the-pull-request = Writing the pull request…
