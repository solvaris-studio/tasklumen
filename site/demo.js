// Shows the demo in the place of the picture, and loads it only after a click on the button. Without
// this script, or in a new tab, the button is a link to the demo itself.
const button = document.querySelector('.demo .button');
const says = document.querySelector('.demo [role="status"]');
const stories = document.querySelector('.stories');
const memory = document.querySelector('#story-memory');
let demo = null;

function end(why = '') {
  demo?.stop();
  demo = null;
  button.hidden = false;
  says.textContent = why;
  if (why) button.focus();
}

button.addEventListener('click', async (event) => {
  if (event.ctrlKey || event.metaKey || event.shiftKey) return;
  event.preventDefault();
  const words = button.dataset;
  // The demo begins with this story, and its picture says to a screen reader what the demo shows.
  memory.checked = true;
  button.hidden = true;
  says.textContent = words.loading;
  // Whoever came straight to the button does not see the picture above it.
  document.querySelector('.shots').scrollIntoView({ block: 'nearest' });
  try {
    const { canRun, start } = await import('/demo/tasklumen-demo.js');
    if (!canRun()) return end(words.failed);
    // Another picture was chosen in the meantime.
    if (!button.hidden) return;
    demo = start(document.querySelector('.shots'), {
      language: document.documentElement.lang,
      title: words.title,
      onReady: () => (says.textContent = words.ready),
      onFailed: () => end(words.failed),
      onLeave: () => memory.focus(),
    });
  } catch {
    end(words.failed);
  }
});

// Another picture takes the place of the demo.
stories.addEventListener('change', () => end());
