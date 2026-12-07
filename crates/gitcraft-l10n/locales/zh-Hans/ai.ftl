# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.

ai-your-draft-changed-while-this-was =
    { "" }

    生成期间你的草稿已更改。
ai-generated-commit-message = 生成的提交说明
ai-use-generated-message = 使用生成的说明
ai-the-ai-size-limit-was-reached = 已达到 AI 大小限制。GitCraft 根据已更改的文件准备了一份摘要。
ai-your-stash-title-changed-while-this =
    { $text }

    生成期间你的贮藏标题已更改。
ai-generated-stash-title = 生成的贮藏标题
ai-use-generated-title = 使用生成的标题
ai-generated-using-your-selected-ai-connection =
    { $text }

    由你选择的 AI 连接生成。使用前请检查结果。
ai-create-commits-button = 创建 { $count } 个提交
# $list is the proposed commits, one block each.
ai-create-commits-list =
    { $list }

    你可以用“撤销”撤回此操作。
ai-create-commits-title = 创建 { $count } 个提交？
ai-the-request-returned-no-error-details = 请求没有返回错误详情。请重试，或在“{ core-ai-settings }”中测试连接。
ai-could-not-generate-a-commit-message = 无法生成提交说明。{ $error }
ai-checking-which-files-to-share = 正在检查要共享哪些文件…
ai-send-and-continue = 发送并继续
ai-send-these-untracked-files-to-ai = 将这些未跟踪的文件发送给 AI？
ai-writing-a-commit-message = 正在撰写提交说明…
ai-naming-the-stash = 正在为贮藏命名…
ai-grouping-your-changes-into-commits = 正在将你的更改分组为提交…
ai-review-commit-ai-context = 审阅提交的 AI 上下文
ai-close = 关闭
ai-preset-name = 预设名称
ai-instructions = 指令
ai-ai-instruction-preset = AI 指令预设
ai-save-preset = 保存预设
ai-an-instruction-preset-already-has-that = 此功能已有同名的指令预设。
ai-delete-preset = 删除预设
ai-explain-again = 重新解释
ai-explain = 解释：{ $summary }
ai-explaining-the-commit = 正在解释提交…
ai-what-changes = { $branch } 更改了什么
ai-explaining = 正在解释 { $branch }…
ai-no-branch-to-compare-with = 没有可比较的分支
ai-commit-or-stash-your-working-changes = 请先提交或贮藏工作区更改，这样只会重新组合这些提交。
ai-recompose-commits-text =
    { $count ->
        [1] 将撤销此分支上最新的提交（其更改保留在工作目录中），并用 AI 重新组合为新的提交。提交前你可以审阅结果，“撤销”可以恢复原来的提交。
       *[other] 将撤销此分支上最新的 { $count } 个提交（其更改保留在工作目录中），并用 AI 重新组合为新的提交。提交前你可以审阅结果，“撤销”可以恢复原来的提交。
    }
ai-recompose = 重新组合
ai-recompose-commits-title = 用 AI 重新组合 { $count } 个提交？
ai-explain-working-changes = 解释工作区更改
ai-explaining-the-working-changes = 正在解释工作区更改…
ai-merging-both-sides = 正在合并双方…
ai-writing-the-pull-request = 正在撰写拉取请求…
