import { mount } from "./app";
import type { ResumeEntry } from "./config";

const container = document.querySelector<HTMLElement>("#lh-resume-root");
const data = document.querySelector<HTMLScriptElement>("#lh-resume-data");

if (container && data?.textContent) {
  try {
    const resumeEntry = JSON.parse(data.textContent) as ResumeEntry;
    container.style.cssText = "position:fixed;inset:0;z-index:1";
    const root = container.attachShadow({ mode: "open" });
    const app = mount({
      root,
      host: container,
      endpoint: window.location.origin,
      config: {},
      position: "br",
      resumeEntry,
    });
    app.show();
  } catch {
    container.textContent = "This return link could not be opened.";
  }
}
