const fs = require('fs');
const base = process.env.PWD;
for (const f of ["app/src/home.rs", "app/src/documents.rs", "app/src/alerts.rs", "app/src/auth.rs", "app/src/wizard.rs", "app/src/actions.rs"]) {
  const p = base + "/" + f;
  console.log("===== " + f + " =====");
  try {
    console.log(fs.readFileSync(p, "utf8"));
  } catch (e) {
    console.log("ERR " + e.message);
  }
}
