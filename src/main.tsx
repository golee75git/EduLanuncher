import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";
import "./skins.css";
import "./skin-zones.css";
import "./header-buttons.css";
import "./subpage-skins.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
