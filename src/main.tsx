import { createRoot } from "react-dom/client";
import App from "./App";
import { Popover } from "./components/popover/Popover";
import "./styles.css";

// sem o menu do botão direito do navegador (Recarregar, Inspecionar elemento)
document.addEventListener("contextmenu", (e) => e.preventDefault());

// the menu bar panel is a second window running the same bundle
const panel = location.hash === "#popover";
if (panel) document.body.classList.add("popover");
createRoot(document.getElementById("root")!).render(panel ? <Popover /> : <App />);
