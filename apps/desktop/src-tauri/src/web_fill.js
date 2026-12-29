// Fills the login form of a web session. Injected by web.rs, into the session's window only.
// Fills, never submits. The origin check runs inside the document that receives the values.
(function (origin, username, password) {
  "use strict";
  if (window.top !== window || window.location.origin !== origin) return;

  const EDITABLE = "input:not([type=hidden]):not([type=submit]):not([type=button]):not([type=reset]):not([type=image])";
  const USER_NAME = /user|usr|login|e-?mail/i;
  // Login forms are small; settings forms with a password field are usually not.
  const MAX_LOGIN_INPUTS = 6;

  const visible = (element) => !element.disabled && !element.readOnly
    && element.getClientRects().length > 0 && getComputedStyle(element).visibility !== "hidden";
  const isUserField = (element) => ["", "text", "email"].includes((element.getAttribute("type") || "").toLowerCase())
    && (element.autocomplete === "username" || USER_NAME.test(`${element.name} ${element.id}`));

  const loginForm = () => {
    const passwords = [...document.querySelectorAll("input[type=password]")].filter(visible);
    // Two password fields: a password change or a new account.
    if (passwords.length !== 1) return null;
    const secret = passwords[0];
    if (secret.value || secret.autocomplete === "new-password") return null;
    let scope = secret.form;
    if (!scope) {
      // Pages without <form> (ExtJS): the closest ancestor that also holds a user field.
      scope = secret.parentElement;
      while (scope && scope !== document.body && ![...scope.querySelectorAll(EDITABLE)].some(isUserField)) {
        scope = scope.parentElement;
      }
    }
    if (!scope) return null;
    const inputs = [...scope.querySelectorAll(EDITABLE)].filter(visible);
    if (inputs.length > MAX_LOGIN_INPUTS) return null;
    const user = inputs.find(isUserField) || null;
    if (!user && inputs.length > 1) return null;
    if (user && username && user.value && user.value !== username) return null;
    return { user, secret };
  };

  const setValue = (element, value) => {
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
    setter.call(element, value);
    for (const type of ["input", "change"]) element.dispatchEvent(new Event(type, { bubbles: true }));
    element.dispatchEvent(new KeyboardEvent("keyup", { bubbles: true }));
  };

  let timer = 0;
  let deadline = 0;
  // Once the user acts on the page, nothing is filled any more.
  const stop = (event) => {
    if (event && !event.isTrusted) return;
    clearInterval(timer);
    clearTimeout(deadline);
    window.removeEventListener("pointerdown", stop, true);
    window.removeEventListener("keydown", stop, true);
  };
  const attempt = () => {
    const form = loginForm();
    if (!form) return;
    stop();
    if (form.user && username) setValue(form.user, username);
    if (password) setValue(form.secret, password);
  };
  window.addEventListener("pointerdown", stop, true);
  window.addEventListener("keydown", stop, true);
  // The form may be drawn well after the page has loaded.
  timer = setInterval(attempt, 400);
  deadline = setTimeout(() => stop(), 30000);
})
