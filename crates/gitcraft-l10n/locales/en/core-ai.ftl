# Messages from AI providers and coding agents (the back end).
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## agent_status.rs

core-ai-is-not-valid-json-so-gitcraft = { $file } is not valid JSON, so GitCraft left it alone.
core-ai-claude-codes-settings-are-not-an = Claude Code's settings are not an object.
core-ai-claude-codes-hooks-are-not-an = Claude Code's hooks are not an object.
core-ai-codex-already-runs-another-notify-program = Codex already runs another notify program, so GitCraft left it in place.

## agents.rs

core-ai-untitled-session = (untitled session)

## ai.rs

core-ai-your-compatible-ai-server = your compatible AI server
# Where AI settings live. Use the translated Preferences window title and AI section name. Other AI messages include this one, and GitCraft offers a button to open the settings when an error mentions it.
core-ai-settings = Preferences > AI
core-ai-choose-a-supported-provider-in-preferences = Choose a supported provider in { core-ai-settings }.
core-ai-set-the-api-endpoint-url-in = Set the API endpoint URL in { core-ai-settings }.
core-ai-enter-a-complete-http-or-https = Enter a complete http:// or https:// endpoint in { core-ai-settings }.
core-ai-use-an-http-or-https-endpoint = Use an HTTP or HTTPS endpoint without login details or a #fragment. Save the API key separately.
core-ai-set-a-default-model-in-preferences = Set a Default Model in { core-ai-settings }, or a model override for this feature.
core-ai-expected-a-json-object = Expected a JSON object
core-ai-missing-field = Missing field '{ $name }'
core-ai-unexpected-field = Unexpected field '{ $name }'
core-ai-expected-an-array = Expected an array
core-ai-expected-text = Expected text
core-ai-expected-true-or-false = Expected true or false
core-ai-returned-an-invalid-json-answer-try = { $name } returned an invalid JSON answer. Try another model or response mode in { core-ai-settings }.
core-ai-returned-an-incomplete-answer-try-another = { $name } returned an incomplete answer ({ $error }). Try another model.
core-ai-ai-features-are-turned-off-preferences = AI features are turned off ({ core-ai-settings }).
core-ai-add-your-api-key-in-preferences = Add your { $name } API key in { core-ai-settings }.
core-ai-the-model-declined-this-request = The model declined this request.
core-ai-the-answer-was-cut-off-try = The answer was cut off. Try with fewer changes.
core-ai-request-failed = request failed
core-ai-redirected-the-request-update-the-endpoint = { $name } redirected the request. Update the endpoint in { core-ai-settings }.
core-ai-the-ai-response-exceeded-its-10 = The AI response exceeded its 10 MB budget.
core-ai-returned-an-invalid-api-response = { $name } returned an invalid API response.
core-ai-rejected-the-size-of-the-request = { $name } rejected the size of the request.
core-ai-rejected-access-check-the-api-key = { $name } rejected access. Check the API key and endpoint in { core-ai-settings }.
core-ai-is-busy-or-its-rate-limit = { $name } is busy or its rate limit was reached. Try again shortly.
# An error from an AI provider. $status is the HTTP status code; $message is the provider's own text.
core-ai-provider-error = { $provider } error { $status }: { $message }
core-ai-choose-a-response-mode-in-preferences = Choose a response mode in { core-ai-settings }.
core-ai-the-answer-was-cut-off-try-2 = The answer was cut off. Try with fewer changes or increase your server's output limit.
core-ai-the-server-could-not-produce-a = The server could not produce a supported response. Choose a response mode in { core-ai-settings }.
core-ai-the-server-answered-but-did-not = The server answered, but did not pass the connection test.
core-ai-connected-to-the-selected-model-answered = Connected to { $name } — the selected model answered successfully
core-ai-there-are-no-changes-to-describe = There are no changes to describe.
core-ai-provider-default = Provider default
core-ai-provider-model-instructions-first-request =
    Provider · { $name }
    Model · { $model }

    Instructions
    { $instructions }

    First request
    { $prompt }
core-ai-the-ai-returned-an-empty-commit = The AI returned an empty commit summary. Try again or choose a different model in { core-ai-settings }.
core-ai-there-are-no-changes-to-stash = There are no changes to stash.
core-ai-there-are-no-changes-to-tracked = There are no changes to tracked files to explain.
core-ai-has-no-changes-compared-with = { $branch } has no changes compared with { $base }.
core-ai-there-are-no-changes-to-compose = There are no changes to compose into commits.
core-ai-there-are-no-tree-changes-to = There are no tree changes to recompose into commits.
core-ai-has-no-changes-compared-with-2 = { $source } has no changes compared with { $target }.

## ai_cli.rs

core-ai-was-not-found-install-it-or = { $name } was not found. Install it or choose its executable in { core-ai-settings }.
core-ai-run-codex-login-in-a-terminal = Run `codex login` in a terminal and choose ChatGPT, then retry in { core-ai-settings }.
core-ai-run-claude-auth-login-in-a = Run `claude auth login` in a terminal using the same Claude Code folder, sign in with your Claude account, then retry in { core-ai-settings }.
core-ai-sign-in-with-github-in-preferences = Sign in with GitHub in { core-ai-settings }, or run `copilot login` with the same Copilot CLI folder, then retry.
core-ai-choose-an-absolute-config-folder-in = Choose an absolute config folder in { core-ai-settings }.
core-ai-choose-an-absolute-executable-path-in = Choose an absolute executable path in { core-ai-settings }.
core-ai-node-js-is-needed-to-run = Node.js is needed to run this npm installation. Install it or choose the standalone CLI executable.
core-ai-choose-the-exe-file-in-preferences = Choose the { $name } .exe file in { core-ai-settings }.
core-ai-gitcraft-could-not-write-the-response = GitCraft could not write the response schema.
core-ai-update-github-copilot-cli-to-use = Update GitHub Copilot CLI to use it with GitCraft.
core-ai-could-not-prepare-a-temporary-folder = Could not prepare a temporary folder for Copilot sign-in.
core-ai-github-copilot-sign-in-did-not = GitHub Copilot sign-in did not finish. Try again or run `copilot login` in a terminal.
core-ai-could-not-prepare-a-temporary-folder-2 = Could not prepare a temporary folder for discovery.
core-ai-found-a-program-but-it-did = Found a program, but it did not identify itself as { $name }. Choose its executable manually.
core-ai-could-not-prepare-a-temporary-folder-3 = Could not prepare a temporary folder to list models.
core-ai-github-copilot-cli-did-not-return = GitHub Copilot CLI did not return a model list.
core-ai-claude-code-did-not-return-a = Claude Code did not return a model list. Update Claude Code or enter a model ID manually.
core-ai-codex-did-not-return-a-model = Codex did not return a model list.
core-ai-could-not-separate-local-codex-aliases = Could not separate local Codex aliases from ChatGPT models. Update Codex CLI or enter a model ID manually.
core-ai-the-codex-model-list-did-not = The Codex model list did not finish. Try fetching it again.
core-ai-could-not-start = Could not start { $name }.
core-ai-could-not-send-a-request-to = Could not send a request to { $name }.
core-ai-did-not-answer-check-your-sign = { $name } did not answer. Check your sign-in and CLI version.
core-ai-github-copilot-requested-a-tool-during = GitHub Copilot requested a tool during a text-only request.
core-ai-rejected-the-request-check-the-sign = { $name } rejected the request. Check the sign-in, CLI version, and selected model.
core-ai-github-copilot-cli-did-not-start = GitHub Copilot CLI did not start a session.
core-ai-github-copilot-cli-could-not-configure = GitHub Copilot CLI could not configure a text-only session.
core-ai-github-copilot-did-not-return-a = GitHub Copilot did not return a complete structured answer. Try a smaller set of changes or a different model.
core-ai-gitcraft-could-not-create-a-temporary = GitCraft could not create a temporary folder for the AI request.
core-ai-codex-returned-an-unreadable-response = Codex returned an unreadable response.
core-ai-claude-did-not-return-a-complete = Claude did not return a complete structured answer. Try a smaller set of changes or a different model.
core-ai-your-usage-limit-was-reached-try = Your { $name } usage limit was reached. Try again later or choose a different provider in { core-ai-settings }.
core-ai-update-to-use-it-with-gitcraft = Update { $name } to use it with GitCraft, then retry in { core-ai-settings }.
core-ai-could-not-finish-the-request-check = { $name } could not finish the request. Check the sign-in and model in { core-ai-settings }.
core-ai-gitcraft-could-not-start = GitCraft could not start { $name }.
core-ai-timed-out-try-again-or-send = { $name } timed out. Try again or send a smaller set of changes.
core-ai-gitcraft-could-not-wait-for = GitCraft could not wait for { $name }.
core-ai-could-not-send-the-ai-prompt = Could not send the AI prompt.
core-ai-the-ai-process-did-not-receive = The AI process did not receive the complete prompt.
core-ai-could-not-read-the-ai-response = Could not read the AI response.
core-ai-the-ai-process-returned-too-much = The AI process returned too much output.

## ai_context.rs

core-ai-could-not-read-the-selected-changes = Could not read the selected changes for AI context.
core-ai-the-ai-file-preview-expired-review = The AI file preview expired. Review the files again before sending.

## ai_models.rs

core-ai-invalid-ai-endpoint-url = Invalid AI endpoint URL.
core-ai-could-not-locate-the-model-list = Could not locate the model list for this endpoint.
core-ai-save-your-api-key-first-then = Save your { $name } API key first, then fetch models.
core-ai-redirected-the-model-request-set-the = { $name } redirected the model request. Set the endpoint to the final address.
core-ai-rejected-access-to-the-model-list = { $name } rejected access to the model list. Check the saved API key.
core-ai-does-not-expose-a-model-list = { $name } does not expose a model list at this endpoint. You can still enter a model ID manually.
core-ai-returned-http-while-listing-models = { $name } returned HTTP { $code } while listing models.
core-ai-returned-a-model-list-larger-than = { $name } returned a model list larger than 4 MB.
core-ai-did-not-return-a-readable-model = { $name } did not return a readable model list.
core-ai-did-not-return-a-model-list = { $name } did not return a model list. You can enter a model ID manually.
core-ai-the-model-list-did-not-include = The model list did not include its next page.
core-ai-the-model-server-returned-the-same = The model server returned the same page twice.
core-ai-the-model-list-exceeded-the-page = The model list exceeded the page limit. Enter a model ID manually.
core-ai-could-not-read-codex-config = Could not read Codex configuration at { $file }: { $error }
core-ai-invalid-codex-config = Codex configuration at { $file } is not valid TOML, so GitCraft left it unchanged: { $error }
