# Messages de commit, explications et autres assistants IA.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## ai.rs

ai-your-draft-changed-while-this-was =
    { "" }

    Votre brouillon a changé pendant la génération.
ai-generated-commit-message = Message de commit généré
ai-use-generated-message = Utiliser le message généré
ai-the-ai-size-limit-was-reached = La limite de taille de l’IA a été atteinte. GitCraft a préparé un résumé à partir des fichiers modifiés.
ai-your-stash-title-changed-while-this =
    { $text }

    Le titre de votre stash a changé pendant la génération.
ai-generated-stash-title = Titre de stash généré
ai-use-generated-title = Utiliser le titre généré
ai-generated-using-your-selected-ai-connection =
    { $text }

    Généré avec la connexion IA sélectionnée. Relisez le résultat avant de l’utiliser.
ai-create-commits-button =
    { $count ->
        [one] Créer { $count } commit
       *[other] Créer { $count } commits
    }
# $list is the proposed commits, one block each.
ai-create-commits-list =
    { $list }

    Vous pouvez annuler avec Annuler.
ai-create-commits-title =
    { $count ->
        [one] Créer { $count } commit ?
       *[other] Créer { $count } commits ?
    }
ai-the-request-returned-no-error-details = La requête n’a renvoyé aucun détail d’erreur. Réessayez ou testez la connexion dans { core-ai-settings }.
ai-could-not-generate-a-commit-message = Impossible de générer un message de commit. { $error }
ai-checking-which-files-to-share = Vérification des fichiers à partager…
ai-send-and-continue = Envoyer et continuer
ai-send-these-untracked-files-to-ai = Envoyer ces fichiers non suivis à l’IA ?
ai-writing-a-commit-message = Rédaction d’un message de commit…
ai-naming-the-stash = Nommage du stash…
ai-grouping-your-changes-into-commits = Regroupement de vos modifications en commits…
ai-review-commit-ai-context = Vérifier le contexte IA du commit
ai-close = Fermer
ai-preset-name = Nom du préréglage
ai-instructions = Instructions
ai-ai-instruction-preset = Préréglage d’instructions IA
ai-save-preset = Enregistrer le préréglage
ai-an-instruction-preset-already-has-that = Un préréglage d’instructions porte déjà ce nom pour cette fonction.
ai-delete-preset = Supprimer le préréglage
ai-explain-again = Expliquer à nouveau
ai-explain = Expliquer : { $summary }
ai-explaining-the-commit = Explication du commit…
ai-what-changes = Ce que { $branch } modifie
ai-explaining = Explication de { $branch }…
ai-no-branch-to-compare-with = Aucune branche avec laquelle comparer
ai-commit-or-stash-your-working-changes = Validez ou mettez de côté vos modifications en cours d’abord, pour ne recomposer que ces commits.
ai-recompose-commits-text =
    { $count ->
        [one] Le commit le plus récent de cette branche est annulé (ses modifications restent dans le dossier de travail) puis recomposé en nouveaux commits avec l’IA. Vous pouvez relire le résultat avant qu’il ne soit validé, et Annuler restaure le commit d’origine.
       *[other] Les { $count } commits les plus récents de cette branche sont annulés (leurs modifications restent dans le dossier de travail) puis recomposés en nouveaux commits avec l’IA. Vous pouvez relire le résultat avant qu’il ne soit validé, et Annuler restaure les commits d’origine.
    }
ai-recompose = Recomposer
ai-recompose-commits-title =
    { $count ->
        [one] Recomposer { $count } commit avec l’IA ?
       *[other] Recomposer { $count } commits avec l’IA ?
    }
ai-explain-working-changes = Expliquer les modifications en cours
ai-explaining-the-working-changes = Explication des modifications en cours…
ai-merging-both-sides = Fusion des deux côtés…
ai-writing-the-pull-request = Rédaction de la pull request…
