import React from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import { installDevMock } from "./devMock";
import "./styles.css";

installDevMock();

createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
