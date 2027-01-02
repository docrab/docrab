// The guide's controls are separate from the published component behavior.
(() => {
  const root=document.documentElement;
  const theme=document.getElementById('switch');
  const controls=document.querySelector('.controls');
  function setTheme(name){
    root.dataset.theme=name;
    const label=name==='dark'?'Use light theme':'Use dark theme';
    theme.title=label;
    theme.setAttribute('aria-label',label);
  }
  setTheme(matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light');
  controls.hidden=false;
  theme.onclick=()=>setTheme(root.dataset.theme==='dark'?'light':'dark');
  const modes=[...document.querySelectorAll('.modes button')];
  const sections=[...document.querySelectorAll('.demo')];
  function section(){
    return sections.filter(s=>s.getBoundingClientRect().top<=145).pop() || sections[0];
  }
  function change(source){
    const keep=section();
    const before=keep.getBoundingClientRect().top;
    root.classList.toggle('source-mode', source);
    document.querySelectorAll('.sample-code').forEach(p=>p.hidden=!source);
    modes.forEach((m,i)=>m.setAttribute('aria-pressed',String(i===Number(source))));
    window.scrollBy(0, keep.getBoundingClientRect().top-before);
  }
  modes[0].onclick=()=>change(false);
  modes[1].onclick=()=>change(true);
  const links=[...document.querySelectorAll('.rail a')];
  function select(){
    const active=Math.ceil(window.scrollY+innerHeight)>=document.documentElement.scrollHeight-2
       ? sections.at(-1) : section();
    links.forEach(a=>{
      if(a.hash==='#'+active.id)a.setAttribute('aria-current','location');
      else a.removeAttribute('aria-current');
    });
  }
  window.addEventListener('scroll',select,{passive:true});
  window.addEventListener('resize',select);
  window.addEventListener('hashchange',()=>{
    const el=document.getElementById(location.hash.slice(1));
    if(el?.closest('.rendered') && root.classList.contains('source-mode')){
      change(false);
      el.scrollIntoView();
    }
  });
  select();
})();
