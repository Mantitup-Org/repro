import { card } from "./card";
import { byNewest } from "./dates";
import { filterBar } from "./filters";
import { photos } from "./photos";

const app = document.querySelector<HTMLElement>("#app")!;
app.innerHTML = filterBar(photos) + [...photos].sort(byNewest).map(card).join("");
