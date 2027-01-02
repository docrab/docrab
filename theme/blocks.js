// Optional enhancement. All content is visible in the static markup.
(() => {
  const groups = new Map();
  document.querySelectorAll('.dc-tabs').forEach((group, i) => {
    const panels = Array.from(group.children).filter(el => el.classList.contains('dc-panel'));
    const titles = panels.map(p => p.querySelector(':scope > [data-tab-title]'));
    if (!panels.length || titles.some(t => !t || !t.textContent.trim())) return;
    const bar = document.createElement('div');
    bar.setAttribute('role', 'tablist');
    bar.setAttribute('aria-label', group.dataset.label || 'Options');
    function fresh(id) {
      while (document.getElementById(id)) id += '-';
      return id;
    }
    const buttons = panels.map((p,j) => {
      const b = document.createElement('button');
      b.type = 'button';
      b.id = fresh('dc-tab-' + i + '-' + j);
      if (!p.id) p.id = fresh('dc-panel-' + i + '-' + j);
      b.textContent = titles[j].textContent;
      b.setAttribute('role','tab');
      b.setAttribute('aria-controls',p.id);
      p.setAttribute('role','tabpanel');
      p.setAttribute('aria-labelledby',b.id);
      p.tabIndex = 0;
      titles[j].hidden = true;
      bar.append(b);
      b.addEventListener('click', () => select(j));
      b.addEventListener('keydown', e => {
        const n = panels.length;
        const to = {ArrowLeft:(j+n-1)%n, ArrowRight:(j+1)%n, Home:0, End:n-1}[e.key];
        if (!Number.isInteger(to)) return;
        e.preventDefault();
        select(to);
        buttons[to].focus();
      });
      return b;
    });
    function select(index) {
      buttons.forEach((b,j) => {
        b.tabIndex = j === index ? 0 : -1;
        b.setAttribute('aria-selected', String(j === index));
        panels[j].hidden = j !== index;
      });
    }
    groups.set(group,{panels,select});
    group.prepend(bar);
    select(0);
  });
  function reveal() {
    let id;
    try {id = decodeURIComponent(location.hash.slice(1));} catch {return;}
    const target = document.getElementById(id);
    if (!target) return;
    let changed = false;
    for (let el=target; el; el=el.parentElement) {
      if (el.matches('details:not([open])')) { el.open=true; changed=true; }
      if (el.matches('.dc-panel[hidden]')) {
        const g=groups.get(el.parentElement);
        if (g) { g.select(g.panels.indexOf(el)); changed=true; }
      }
    }
    if (changed) target.scrollIntoView({block:'start'});
  }
  window.addEventListener('hashchange', reveal);
  reveal();
  let folded = [];
  window.addEventListener('beforeprint', () => {
    folded = [...document.querySelectorAll('.dc-details:not([open])')];
    folded.forEach(d => d.open = true);
  });
  window.addEventListener('afterprint', () => folded.forEach(d => d.open = false));
})();
