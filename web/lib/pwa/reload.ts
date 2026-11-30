/** Full page reload. Its own module so tests can replace it (jsdom's
 *  `location.reload` cannot be stubbed). */
export function reloadPage(): void {
  window.location.reload();
}
