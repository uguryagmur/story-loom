// Puts the downloads for the visitor's own system first. Phones, tablets and computers with other
// processors have none, so for them the list stays as it is.
(() => {
  const { userAgent, maxTouchPoints } = navigator;
  const system = /Windows NT/.test(userAgent) ? "windows"
    : /Macintosh/.test(userAgent) && maxTouchPoints < 2 ? "mac" // an iPad says it is a Mac
    : /Linux x86_64/.test(userAgent) && !/Android/.test(userAgent) ? "linux" : "";
  const own = document.querySelector(`.systems [data-system="${system}"]`);
  if (!own) return;
  own.classList.add("yours-first");
  own.parentElement.prepend(own);
})();
