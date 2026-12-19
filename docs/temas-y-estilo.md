# Temas y estilo visual

Toda funcionalidad nueva o modificada debe integrarse con los temas de Focus. Debe verse coherente con el tema seleccionado y funcionar tanto en modo claro como en modo oscuro.

## Temas disponibles

La aplicación ofrece Medianoche, Océano, Bosque, Amatista, Ámbar y Borgoña. La selección de color y el modo claro/oscuro se gestionan desde el menú de usuario y se guardan en el navegador.

## Reglas para interfaces nuevas

- Usa las variables CSS definidas en `resources/css/app.css` para acentos, superficies, texto, bordes y estados. Entre ellas: `--app-accent`, `--app-accent-text`, `--app-accent-soft`, `--app-page`, `--app-surface`, `--app-text`, `--app-muted` y `--app-border`.
- No fijes colores de marca en clases como `blue-500`, `emerald-500` o valores hexadecimales para botones, barras, iconos o estados decorativos. Deben reaccionar al tema activo mediante las variables de tema.
- Usa superficies y controles compartidos (`surface`, estilos `app-*` y componentes PrimeVue ya configurados) para mantener contraste y consistencia en ambos modos.
- Si una señal necesita comunicar un estado semántico —por ejemplo, una advertencia o un error— conserva su significado y asegúrate de que contraste bien en todos los temas. No uses el color como única forma de expresar el estado: acompáñalo con texto, icono o signo.
- Revisa los seis temas en modo claro y oscuro cuando el cambio introduzca colores propios, gráficos, indicadores o estados seleccionados.

## Implementación

Los tokens y variantes de tema viven en `resources/css/app.css`. El selector, la persistencia de preferencias y el cambio claro/oscuro viven en `resources/js/components/AppNavigation.vue`. Las páginas Inertia reciben el layout compartido desde `resources/js/app.ts` y `resources/js/layouts/AppLayout.vue`.
