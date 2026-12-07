# Spanish. A message missing here shows in English. See docs/TRANSLATING.md.

ai-your-draft-changed-while-this-was =
    { "" }

    Tu borrador cambió mientras se generaba esto.
ai-generated-commit-message = Mensaje de commit generado
ai-use-generated-message = Usar el mensaje generado
ai-the-ai-size-limit-was-reached = Se alcanzó el límite de tamaño de la IA. GitCraft preparó un resumen a partir de los archivos modificados.
ai-your-stash-title-changed-while-this =
    { $text }

    El título de tu stash cambió mientras se generaba esto.
ai-generated-stash-title = Título de stash generado
ai-use-generated-title = Usar el título generado
ai-generated-using-your-selected-ai-connection =
    { $text }

    Generado con la conexión de IA que elegiste. Revisa el resultado antes de usarlo.
ai-create-commits-button =
    { $count ->
        [one] Crear { $count } commit
       *[other] Crear { $count } commits
    }
ai-create-commits-list =
    { $list }

    Puedes deshacerlo con Deshacer.
ai-create-commits-title =
    { $count ->
        [one] ¿Crear { $count } commit?
       *[other] ¿Crear { $count } commits?
    }
ai-the-request-returned-no-error-details = La solicitud no devolvió detalles del error. Inténtalo de nuevo o prueba la conexión en { core-ai-settings }.
ai-could-not-generate-a-commit-message = No se pudo generar un mensaje de commit. { $error }
ai-checking-which-files-to-share = Comprobando qué archivos compartir…
ai-send-and-continue = Enviar y continuar
ai-send-these-untracked-files-to-ai = ¿Enviar estos archivos sin seguimiento a la IA?
ai-writing-a-commit-message = Escribiendo un mensaje de commit…
ai-naming-the-stash = Poniendo nombre al stash…
ai-grouping-your-changes-into-commits = Agrupando tus cambios en commits…
ai-review-commit-ai-context = Revisar el contexto de IA del commit
ai-close = Cerrar
ai-preset-name = Nombre del ajuste predefinido
ai-instructions = Instrucciones
ai-ai-instruction-preset = Instrucciones de IA predefinidas
ai-save-preset = Guardar ajuste predefinido
ai-an-instruction-preset-already-has-that = Ya hay unas instrucciones predefinidas con ese nombre para esta función.
ai-delete-preset = Eliminar ajuste predefinido
ai-explain-again = Explicar de nuevo
ai-explain = Explicar: { $summary }
ai-explaining-the-commit = Explicando el commit…
ai-what-changes = Qué cambia { $branch }
ai-explaining = Explicando { $branch }…
ai-no-branch-to-compare-with = No hay ninguna rama con la que comparar
ai-commit-or-stash-your-working-changes = Primero confirma o guarda en un stash tus cambios de trabajo, para que solo se recompongan estos commits.
ai-recompose-commits-text =
    { $count ->
        [one] Se deshace el commit más reciente de esta rama (sus cambios se quedan en la carpeta de trabajo) y la IA lo vuelve a componer en commits nuevos. Puedes revisar el resultado antes de confirmarlo, y Deshacer recupera el commit original.
       *[other] Se deshacen los { $count } commits más recientes de esta rama (sus cambios se quedan en la carpeta de trabajo) y la IA los vuelve a componer en commits nuevos. Puedes revisar el resultado antes de confirmarlo, y Deshacer recupera los commits originales.
    }
ai-recompose = Recomponer
ai-recompose-commits-title =
    { $count ->
        [one] ¿Recomponer { $count } commit con IA?
       *[other] ¿Recomponer { $count } commits con IA?
    }
ai-explain-working-changes = Explicar los cambios de trabajo
ai-explaining-the-working-changes = Explicando los cambios de trabajo…
ai-merging-both-sides = Fusionando ambos lados…
ai-writing-the-pull-request = Escribiendo el pull request…
