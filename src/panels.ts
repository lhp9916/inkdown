const sidebarTabs = document.querySelectorAll<HTMLButtonElement>(".sidebar-tab");
const panels = document.querySelectorAll<HTMLElement>("[data-panel-container]");

for (const tab of sidebarTabs) {
  tab.addEventListener("click", () => {
    const activePanel = tab.dataset.panel;
    for (const item of sidebarTabs) {
      item.classList.toggle("active", item === tab);
    }
    for (const panel of panels) {
      panel.classList.toggle("active", panel.dataset.panelContainer === activePanel);
    }
  });
}
