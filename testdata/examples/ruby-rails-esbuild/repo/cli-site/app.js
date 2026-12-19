// The site of the command-line program: it copies the install command.
document.querySelector("h1").addEventListener("click", () => {
  navigator.clipboard.writeText("curl -fsSL https://example.com/install.sh | sh");
});
