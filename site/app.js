const entries = [
  { name: "Starstruck", kind: "achievement", image: "starstruck.svg", summary: "A repository receives genuine community stars.", status: "Check current GitHub eligibility", caution: false, keywords: "repository stars community project" },
  { name: "Quickdraw", kind: "achievement", image: "quickdraw.svg", summary: "A qualifying issue or pull request is closed quickly.", status: "Check current GitHub eligibility", caution: false, keywords: "issue pull request close response" },
  { name: "Pair Extraordinaire", kind: "achievement", image: "pair-extraordinaire.svg", summary: "Recognises genuine co-authored work in merged pull requests.", status: "Check current GitHub eligibility", caution: false, keywords: "pair collaboration coauthor commits" },
  { name: "Pull Shark", kind: "achievement", image: "pull-shark.svg", summary: "Recognises pull requests that are merged.", status: "Check current GitHub eligibility", caution: false, keywords: "pull request merge code review" },
  { name: "Galaxy Brain", kind: "achievement", image: "galaxy-brain.svg", summary: "Recognises accepted answers in GitHub Discussions.", status: "Check current GitHub eligibility", caution: false, keywords: "discussion answer accepted" },
  { name: "YOLO", kind: "achievement", image: "yolo.svg", summary: "Associated with a pull request merged without review.", status: "Understand the review trade-off", caution: true, keywords: "merge review pull request" },
  { name: "Public Sponsor", kind: "achievement", image: "public-sponsor.svg", summary: "Associated with public support through GitHub Sponsors.", status: "Check current GitHub eligibility", caution: false, keywords: "sponsor sponsorship support" },
  { name: "Heart on Your Sleeve", kind: "experimental", image: "heart-on-your-sleeve.svg", summary: "Appears in older community achievement catalogues.", status: "Reported disabled in community reference (2026-07-25)", caution: true, keywords: "heart reaction older community catalogue" },
  { name: "Open Sourcerer", kind: "experimental", image: "open-sourcerer.svg", summary: "Appears in older community achievement catalogues.", status: "Reported disabled in community reference (2026-07-25)", caution: true, keywords: "open source contributor older community catalogue" },
  { name: "Arctic Code Vault Contributor", kind: "historical", summary: "Recognised contributions to repositories selected for the 2020 GitHub Archive Program.", status: "Historical — no longer earnable", caution: false, keywords: "archive vault 2020" },
  { name: "Mars 2020 Contributor", kind: "historical", summary: "Historical recognition connected with code used in the Mars 2020 helicopter mission.", status: "Historical — no longer generally earnable", caution: false, keywords: "mars helicopter perseverance" },
  { name: "GitHub Pro", kind: "highlight", summary: "A profile highlight associated with GitHub Pro subscription status.", status: "Profile highlight, not an achievement badge", caution: false, keywords: "subscription plan" },
  { name: "Developer Program Member", kind: "highlight", summary: "A highlight associated with the GitHub Developer Program.", status: "Program membership", caution: false, keywords: "developer program membership" },
  { name: "Security Bug Bounty Hunter", kind: "highlight", summary: "Recognition associated with GitHub Security research.", status: "Program recognition", caution: false, keywords: "security bounty researcher" },
  { name: "GitHub Campus Expert", kind: "highlight", summary: "A highlight associated with the Campus Experts program.", status: "Program participation", caution: false, keywords: "campus student expert" },
  { name: "Security Advisory Credit", kind: "highlight", summary: "Recognition associated with accepted security advisory contributions.", status: "Contribution recognition", caution: false, keywords: "security advisory credit" }
];

const grid = document.querySelector("#card-grid");
const search = document.querySelector("#search");
const count = document.querySelector("#result-count");
const empty = document.querySelector("#empty-state");
const filterButtons = [...document.querySelectorAll("[data-filter]")];
let activeFilter = "all";

const labels = {
  achievement: "Achievement reference",
  experimental: "Experimental / disabled",
  historical: "Historical",
  highlight: "Profile highlight"
};

function createCard(entry) {
  const article = document.createElement("article");
  article.className = "entry-card";

  const top = document.createElement("div");
  top.className = "card-top";

  if (entry.image) {
    const image = document.createElement("img");
    image.src = `assets/badges/${entry.image}`;
    image.alt = `${entry.name} original practice illustration`;
    image.loading = "lazy";
    top.append(image);
  } else {
    const symbol = document.createElement("span");
    symbol.className = "brand-mark";
    symbol.setAttribute("aria-hidden", "true");
    symbol.textContent = entry.kind === "historical" ? "H" : "★";
    top.append(symbol);
  }

  const type = document.createElement("span");
  type.className = "entry-type";
  type.textContent = labels[entry.kind];
  top.append(type);

  const heading = document.createElement("h3");
  heading.textContent = entry.name;
  const description = document.createElement("p");
  description.textContent = entry.summary;
  const status = document.createElement("span");
  status.className = "entry-status";
  if (entry.caution) status.classList.add("caution");
  if (entry.kind === "historical") status.classList.add("historical");
  status.textContent = entry.status;

  article.append(top, heading, description, status);
  return article;
}

function render() {
  const query = search.value.trim().toLowerCase();
  const filtered = entries.filter((entry) => {
    const matchesFilter = activeFilter === "all" || entry.kind === activeFilter;
    const haystack = `${entry.name} ${entry.summary} ${entry.status} ${labels[entry.kind]} ${entry.keywords}`.toLowerCase();
    return matchesFilter && haystack.includes(query);
  });

  grid.replaceChildren(...filtered.map(createCard));
  count.textContent = `${filtered.length} of ${entries.length} entries`;
  empty.hidden = filtered.length !== 0;
  grid.hidden = filtered.length === 0;
}

search.addEventListener("input", render);
filterButtons.forEach((button) => {
  button.addEventListener("click", () => {
    activeFilter = button.dataset.filter;
    filterButtons.forEach((item) => {
      const selected = item === button;
      item.classList.toggle("active", selected);
      item.setAttribute("aria-pressed", String(selected));
    });
    render();
  });
});

render();
