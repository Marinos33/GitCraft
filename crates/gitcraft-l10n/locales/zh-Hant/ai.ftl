# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.

ai-your-draft-changed-while-this-was =
    { "" }

    產生期間你的草稿已更改。
ai-generated-commit-message = 產生的提交說明
ai-use-generated-message = 使用產生的說明
ai-the-ai-size-limit-was-reached = 已達到 AI 大小限制。GitCraft 根據已更改的檔案準備了一份摘要。
ai-your-stash-title-changed-while-this =
    { $text }

    產生期間你的貯藏標題已更改。
ai-generated-stash-title = 產生的貯藏標題
ai-use-generated-title = 使用產生的標題
ai-generated-using-your-selected-ai-connection =
    { $text }

    由你選擇的 AI 連線產生。使用前請檢查結果。
ai-create-commits-button = 建立 { $count } 個提交
# $list is the proposed commits, one block each.
ai-create-commits-list =
    { $list }

    你可以用「復原」撤回此操作。
ai-create-commits-title = 建立 { $count } 個提交？
ai-the-request-returned-no-error-details = 請求沒有傳回錯誤詳情。請重試，或在「{ core-ai-settings }」中測試連線。
ai-could-not-generate-a-commit-message = 無法產生提交說明。{ $error }
ai-checking-which-files-to-share = 正在檢查要共享哪些檔案…
ai-send-and-continue = 傳送並繼續
ai-send-these-untracked-files-to-ai = 將這些未追蹤的檔案傳送給 AI？
ai-writing-a-commit-message = 正在撰寫提交說明…
ai-naming-the-stash = 正在為貯藏命名…
ai-grouping-your-changes-into-commits = 正在將你的更改分組為提交…
ai-review-commit-ai-context = 審閱提交的 AI 上下文
ai-close = 關閉
ai-preset-name = 預設名稱
ai-instructions = 指令
ai-ai-instruction-preset = AI 指令預設
ai-save-preset = 儲存預設
ai-an-instruction-preset-already-has-that = 此功能已有同名的指令預設。
ai-delete-preset = 刪除預設
ai-explain-again = 重新解釋
ai-explain = 解釋：{ $summary }
ai-explaining-the-commit = 正在解釋提交…
ai-what-changes = { $branch } 更改了什麼
ai-explaining = 正在解釋 { $branch }…
ai-no-branch-to-compare-with = 沒有可比較的分支
ai-commit-or-stash-your-working-changes = 請先提交或貯藏工作區更改，這樣只會重新組合這些提交。
ai-recompose-commits-text =
    { $count ->
        [1] 將復原此分支上最新的提交（其更改保留在工作目錄中），並用 AI 重新組合為新的提交。提交前你可以審閱結果，「復原」可以恢復原來的提交。
       *[other] 將復原此分支上最新的 { $count } 個提交（其更改保留在工作目錄中），並用 AI 重新組合為新的提交。提交前你可以審閱結果，「復原」可以恢復原來的提交。
    }
ai-recompose = 重新組合
ai-recompose-commits-title = 用 AI 重新組合 { $count } 個提交？
ai-explain-working-changes = 解釋工作區更改
ai-explaining-the-working-changes = 正在解釋工作區更改…
ai-merging-both-sides = 正在合併雙方…
ai-writing-the-pull-request = 正在撰寫拉取請求…
