# Agents de codage, worktrees et terminal.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## agents.rs

agents-choose-a-coding-agent-in-preferences = Choisissez un agent de codage dans Préférences > Outils externes.
agents-this-session-has-an-invalid-resume = Cette session a un identifiant de reprise non valide.
agents-choose-powershell-in-terminal-preferences-to = Choisissez PowerShell dans les préférences du terminal pour utiliser ce chemin d’exécutable.
agents-no-saved-sessions = Aucune session enregistrée
agents-recent-saved-activity = Activité récente enregistrée
agents-saved-turn-completed = Échange enregistré terminé
agents-older-saved-activity = Activité plus ancienne enregistrée
agents-agent = Agent
agents-new-branch-name = Nom de la nouvelle branche
agents-start = Démarrer
agents-start-an-agent-session-in-a = Démarrer une session d’agent dans un nouveau worktree
agents-start-an-agent-session-for-this = Démarrer une session d’agent pour ce ticket
agents-adding-worktree = Ajout du worktree…
agents-open-a-repository-to-see-its = Ouvrez un dépôt pour voir ses worktrees et ses sessions de codage enregistrées.
agents-coding-agent = Agent de codage
agents-worktrees = Worktrees
agents-filter-worktrees-and-sessions = Filtrer les worktrees et les sessions
agents-sort-as-git-lists-them = Tri : ordre de Git
agents-sort-by-branch-name = Tri : nom de branche
agents-sort-latest-agent-activity-first = Tri : activité d’agent la plus récente d’abord
agents-choose-coding-agent = Choisir un agent de codage
agents-agent-preferences = Préférences de l’agent
agents-start-in-this-repositorys-terminal = Démarrer dans le terminal de ce dépôt
agents-more-agent-options = Plus d’options d’agent
agents-choose-a-coding-agent = Choisir un agent de codage
agents-start-session = Démarrer une session { $agent }
agents-start-in-a-new-worktree-now = Démarrer maintenant dans un nouveau worktree
agents-start-in-new-worktree = Démarrer dans un nouveau worktree…
agents-finding-saved-sessions = Recherche des sessions enregistrées…
agents-could-not-read-saved-sessions = Impossible de lire les sessions enregistrées.
agents-no-recent-hook-reports = Aucun rapport de hook récent
agents-enable-the-hook-for-claude-code = Activez le hook pour Claude Code ou Codex CLI, puis redémarrez l’agent dans son worktree.
agents-agent-preferences-2 = Préférences de l’agent
agents-no-matching-worktrees-or-sessions = Aucun worktree ni session correspondant.
agents-codex-cli-and-claude-code-session = Historique des sessions Codex CLI et Claude Code
agents-runs-in-the-terminal = { " " }· { $agent } s’exécute dans le terminal.
agents-open-worktree = Ouvrir le worktree
agents-view-working-changes = Voir les modifications en cours
agents-worktree-actions = Actions du worktree
agents-start-here = Démarrer { $agent } ici
agents-show-agent-terminal = Afficher le terminal de l’agent
agents-no-terminal-is-running-in-this = Aucun terminal ne s’exécute dans ce worktree.
agents-copy-worktree-path = Copier le chemin du worktree
agents-view-changes = Voir les modifications
agents-locked = Verrouillé
agents-no-file-changes = Aucune modification de fichier
agents-changes-unavailable = Modifications indisponibles
agents-loading-changes = Chargement des modifications…
agents-running = En cours
agents-waiting-for-you = En attente de vous
agents-asking-permission = Demande d’autorisation
agents-done = Terminé
agents-hook-report = Rapport de hook · { $when }
agents-reported-worktree-working-folder =
    Signalé { $recorded }
    Worktree · { $path }
    Dossier de travail · { $cwd }
agents-wants-to-use = Souhaite utiliser { $tool }
agents-allow = Autoriser
agents-deny = Refuser
agents-sessions =
    { $count ->
        [one] { $count } session
       *[other] { $count } sessions
    }
agents-session-history-reflects-activity-saved-by = L’historique des sessions reflète l’activité enregistrée par l’agent.
agents-resume = Reprendre
agents-copy-resume-command = Copier la commande de reprise
agents-copy-session-id = Copier l’identifiant de session
agents-resume-session = Reprendre la session
agents-browse-all-sessions =
    { $count ->
        [one] Parcourir { $count } session
       *[other] Parcourir { $count } sessions
    }
agents-show-recent-sessions = Afficher les sessions récentes

## terminal.rs

agents-terminal = Terminal { $number }
agents-new-terminal = Nouveau terminal
agents-kill-this-terminal-session = Fermer cette session de terminal
agents-minimize-the-terminal = Réduire le terminal
agents-restore-the-terminal = Restaurer le terminal
agents-find-in-terminal-ctrl-shift-f = Rechercher dans le terminal (Ctrl+Maj+F)
agents-hide-the-terminal-ctrl = Masquer le terminal (Ctrl+`)
agents-the-terminal-could-not-start = Le terminal n’a pas pu démarrer : { $error }
agents-the-shell-has-exited-open-a = Le shell s’est arrêté. Ouvrez un nouveau terminal avec +.
agents-input-not-sent = Entrée non envoyée : { $error }
agents-copy = Copier
agents-paste = Coller
agents-clear = Effacer
agents-find-in-terminal = Rechercher dans le terminal
agents-no-match = Aucun résultat
agents-previous-match-shift-enter = Résultat précédent (Maj+Entrée)
agents-next-match-enter = Résultat suivant (Entrée)
agents-close-terminal-search-esc = Fermer la recherche du terminal (Échap)
