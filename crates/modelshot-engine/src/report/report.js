"use strict";
(() => {
  const $ = id => document.getElementById(id);
  const report = JSON.parse($("data").textContent);
  const { baseline: old, latest: run, comparison: cmp, redacted } = report;
  const percent = n => n == null ? "—" : (100 * n).toFixed(1) + "%";
  const signed = n => n == null ? "—" : (n > 0 ? "+" : "") + (n * 100).toFixed(1) + " pp";
  const scoreColor = v => v == null || Math.abs(v) < 1e-10 ? "" : v < 0 ? "bad" : "green";
  const group = (s,track) => s?.summary.groups.find(g => !g.category && g.track === track);
  const delta = track => cmp?.groups.find(g => !g.category && g.track === track);
  // Whether both scores of a comparison rest on every planned answer.
  const complete = d => d.usable === d.tasks &&
    [d.before_coverage,d.after_coverage].every(c => c.graded === c.total) &&
    (d.matched_attempts == null || d.matched_attempts === d.before_coverage.total);
  // Right answers in another form, and those without a clear final answer.
  const missed = c => [c.format_only ? c.format_only + " format-only" : "",
    c.unclear ? c.unclear + " unclear" : ""].filter(Boolean).join(" · ");
  function answered(c) {
    const n = c.graded ?? c.scored_responses, total = c.total ?? c.responses;
    return (n < total ? "PARTIAL · " : "") + n + "/" + total + " graded";
  }
  const coverage = c => c ? [answered(c),missed(c)].filter(Boolean).join(" · ") : "";
  function node(parent, tag, text, cls) {
    const n = document.createElement(tag);
    if (text != null) n.textContent = text;
    if (cls) n.className = cls;
    parent.append(n);
    return n;
  }
  // Two short lines. One long line would push the last columns out of a table.
  function covered(cell,c) {
    for (const line of c ? [answered(c),missed(c)].filter(Boolean) : []) node(cell,"div",line,"small");
  }
  function fold(parent,title,value) {
    const d = node(parent, "details");
    node(d, "summary", title);
    if (value != null) node(d,"pre",typeof value === "string" ? value : JSON.stringify(value,null,2));
    return d;
  }
  const note = text => node($("alerts"), "div", text, "note");
  const label = (text,color) => node($("labels"), "span", text, "badge " + color);
  label(old ? "Comparison" : "Snapshot","green");
  if (run.simulated) label("Simulated","gold");
  if (redacted) label("Redacted","gold");
  if (report.method) label(report.method,"");
  for (const [name,r] of [["Baseline",old], [old?"Latest":"Snapshot",run]]) {
    if (r?.summary.groups.some(g=>!g.category && g.scored_responses < g.responses)) {
      label(name+" partial","gold");
    } else if (r?.meta?.kind==="recovery") label(name+" recovered","");
  }
  $("print").onclick = () => window.print();
  const changed = field => old && old[field] !== run[field] ? old[field] + " → " + run[field] : run[field];
  $("title").textContent = redacted ? "Evaluation summary" :
    old ? old.name + " → " + run.name : run.name;
  $("subtitle").textContent = redacted ? "Aggregate results only. Source text, identity, billing and configuration omitted." :
    [run.meta.pack?.[0], changed("provider"), changed("time"), run.meta.generator, run.meta.grader].filter(Boolean).join("   ·   ");
  function card(name,main,description,compact=false) {
    const el = node($("cards"), "article", null, "card");
    node(el, "span", name, "label");
    node(el, "div", main, "metric" + (compact ? " compact" : ""));
    node(el, "p", description);
  }
  for (const track of ["replay","fresh"]) {
    const d = delta(track);
    const latest = group(run,track);
    if (!latest) {
      if(track==="fresh" && !run.legacy) card("Fresh","N/A","Fixed collection · Replay only");
      continue;
    }
    const earlier = group(old,track);
    const before = d ? d.before : earlier?.mean;
    const after = d ? d.after : latest.mean;
    const diff = before == null || after == null ? null : after - before;
    const name = track === "replay" ? "Replay score" : "Fresh score";
    const missing = [latest,earlier].some(g=>g && g.scored_responses < g.responses);
    const partial = missing || d && !complete(d);
    if (!partial) {
      card(name,percent(after),coverage(latest) +
        (old ? " · From " + percent(before) + " (" + coverage(earlier) + ") · " + signed(diff) : ""));
    } else if (old) {
      // Both values rest on what the two runs have in common, so neither is
      // the score of a whole run. Lead with the change and say so.
      const how = " graded the same way in both runs. ";
      const several = d.before_coverage.total > d.tasks;
      const count = several ? d.matched_attempts : d.usable;
      const basis = track === "fresh" ? "skills" : count + (several ? " attempt" : " question") + (count === 1 ? "" : "s");
      const whole = [earlier.mean,latest.mean].map(percent);
      card(name + " change",signed(diff),(d.usable ? percent(before) + " → " + percent(after) + " on the " + basis :
        "No " + (track === "fresh" ? "skill" : "question")) + how +
        "Baseline " + coverage(earlier) + ". Latest " + coverage(latest) + "." +
        (whole[0] !== percent(before) || whole[1] !== percent(after) ? " Every graded answer: " + whole.join(" → ") + "." : ""));
    } else {
      // An incomplete run must not read like a complete one.
      card(name,latest.scored_responses + "/" + latest.responses + " graded",
        latest.mean == null ? "PARTIAL · No score without a graded answer" :
        ["PARTIAL",percent(latest.mean)+" on the graded answers",missed(latest)].filter(Boolean).join(" · "),true);
    }
  }
  const ops = run.summary.operations;
  const graded = run.summary.groups.filter(g=>!g.category).reduce((n,g)=>n+g.scored_responses,0);
  card("Graded responses",graded + " / " + ops.responses,(ops.responses-graded) + " unscored or filtered");
  function money(op) {
    if (op.known_usd == null) return "Unavailable";
    return "$" + op.known_usd + (op.unreported || op.linked_billing ? " (partial)" : "");
  }
  if(redacted) card("Complete responses",String(ops.status.complete || 0),"Billing details omitted");
  else card("Reported charges",run.simulated ? "Simulation" : money(ops),run.simulated ? "No inference calls" :
    ops.charges ? ops.charges + " reported · " + ops.unreported + " unreported" : "No per-request charge available",true);
  if (!cmp && run.simulated) note("Scripted examples only. These scores say nothing about a real model.");
  for (const w of [...(cmp?.told || []),...(cmp?.warnings || [])]) note(w);
  if (redacted && cmp?.changed?.length) note("Changed between the runs: " + cmp.changed.join(", ") + ".");
  if(cmp?.fresh_mix && Object.keys(cmp.fresh_mix).length) {
    const mix=fold($("alerts"),"Fresh operations by design level");
    const counts=table(node(mix,"div",null,"scroll"),["Operation","Baseline","Latest"]);
    for(const [name,values] of Object.entries(cmp.fresh_mix)){
      const tr=node(counts,"tr");
      for(const field of [name,...values])node(tr,"td",field);
    }
  }
  if (cmp?.configuration_changes?.length) {
    const d=fold($("alerts"),"Configuration changes (" + cmp.configuration_changes.length + ")");
    cmp.configuration_changes.forEach(c=>node(d,"p",c));
  }
  if (cmp?.new_gap != null) note("Replay minus fresh   " + signed(cmp.old_gap) + " → " + signed(cmp.new_gap));
  function history() {
    const points=report.history;
    if (points.length < 2) return;
    $("history").hidden=false;
    const legend=node($("chart"),"div",null,"legend");
    node(legend,"span","● Replay","green");
    node(legend,"span","┄ Fresh","bad");
    const svg=document.createElementNS("http://www.w3.org/2000/svg","svg");
    svg.setAttribute("viewBox","0 0 960 204");
    svg.setAttribute("aria-label","Replay and fresh mean scores in chronological order");
    svg.setAttribute("role","img");
    node($("chart"),"div",null,"scroll").append(svg);
    const shape=(type,attrs,parent=svg)=>{
      const el=document.createElementNS(svg.namespaceURI,type);
      for(const [k,v] of Object.entries(attrs)) el.setAttribute(k,v);
      parent.append(el);
      return el;
    };
    for(let i=0;i<5;i++){
      const y=15+i*39;
      shape("line",{x1:55,x2:946,y1:y,y2:y,stroke:"#dce4df"});
      shape("text",{x:1,y:y+4,fill:"#586865","font-size":13}).textContent=(100-i*25)+"%";
    }
    for (const track of ["replay","fresh"]){
      const color=track==="replay"?"#146256":"#ad392c";
      let line="",gap=true;
      points.forEach((p,i)=>{
        if(p[track]==null){ gap=true; return; }
        const x=55+i*887/(points.length-1),y=15+(1-p[track])*156;
        line+=(gap?" M":" L")+x+" "+y;
        gap=false;
        const dot=shape("circle",{cx:x,cy:y,r:track==="replay"?4.5:2.5,fill:color});
        shape("title",{},dot).textContent=p.date+" · "+track+" "+percent(p[track])+" · "+coverage(p[track+"_coverage"]);
      });
      shape("path",{d:line,stroke:color,fill:"none","stroke-width":2.5,"stroke-dasharray":track==="fresh"?"6 5":"none"});
    }
    [0,points.length-1].forEach((i,j)=>{
      shape("text",{x:j?945:55,y:200,"text-anchor":j?"end":"start",fill:"#586865","font-size":13}).textContent=points[i].date;
    });
    fold($("chart"),"History values",points);
  }
  history();
  function table(parent,columns) {
    const root=node(parent,"table");
    const head=node(node(root,"thead"),"tr");
    columns.forEach(label=>node(head,"th",label));
    return node(root,"tbody");
  }
  function meter(tr,score) {
    const td=node(tr,"td");
    if (score != null){
      const bar=node(td,"span",null,"bar");
      node(bar,"i").style.width=percent(score);
    }
    node(td,"span",percent(score));
    return td;
  }
  $("metrics-note").textContent=old ?
    "Replay uses identical challenges. Fresh scores compare matched groups by skill and design difficulty. Changes are in percentage points." +
    (cmp?.groups.some(g=>!complete(g)) ? " Where an answer is not graded the same way in both runs, both scores leave it out, so they can differ from the score of each run." : "") :
    "Each task has equal weight. Repeated answers are averaged within a task. Missing grades are excluded.";
  const groups=table($("groups"),old?
    ["Track / category","Baseline","Latest","Change","95% interval","Slots","p value"] :
    ["Track / category","Mean","Full credit","Graded tasks","Graded responses"]);
  for (const g of cmp?.groups || run.summary.groups.filter(g=>!g.skill)) {
    const tr=node(groups,"tr",null,g.category?"":"total");
    const td=node(tr,"td");
    const text=g.track+" / "+(g.category||"all");
    if (redacted) td.textContent=text;
    else {
      const link=node(td,"button",text,"filter");
      link.onclick=()=>{reset();$("track").value=g.track;$("category").value=g.category||"";filter();$("evidence").scrollIntoView();};
    }
    if(g.category) {
      const bySkill = r=>r?.summary.groups.filter(s=>s.skill && s.category===g.category && s.track===g.track)||[];
      const current=bySkill(run);
      if(current.length) {
        const d=fold(td,"Skills ("+current.length+")");
        if(old)node(d,"p","Per-run means include all graded tasks. Comparison above uses matched evidence.","small");
        const list=table(d,old?["Skill","Baseline","Latest"]:["Skill","Mean","Full credit"]);
        for(const s of current){
          const line=node(list,"tr"), cell=node(line,"td");
          if(redacted) cell.textContent=s.skill;
          else {
            const jump=node(cell,"button",s.skill,"filter");
            jump.onclick=()=>{reset();$("track").value=g.track;$("category").value=g.category;$("skill").value=s.skill;filter();$("evidence").scrollIntoView();};
          }
          if(old) {
            const before=bySkill(old).find(x=>x.skill===s.skill);
            covered(node(line,"td",percent(before?.mean)),before);
          }
          const now=node(line,"td",percent(s.mean));covered(now,s);
          if(!old)node(line,"td",percent(s.pass_rate));
          if(s.saturation)node(now,"div",s.saturation,"bad");
          if(s.repeat_variation!=null)node(now,"div","Mean attempt range "+percent(s.repeat_variation),"small");
        }
      }
    }
    if(old){
      const before=cmp?g.before:group(old,g.track)?.mean;
      const after=cmp?g.after:g.mean;
      const effect=before!=null&&after!=null?after-before:null;
      const baseCell = node(tr,"td",percent(before)), latestCell = meter(tr,after);
      covered(baseCell,g.before_coverage || group(old,g.track));
      covered(latestCell,g.after_coverage || g);
      node(tr,"td",signed(effect),scoreColor(effect));
      const ci=node(tr,"td",g.interval? signed(g.interval.low)+" to "+signed(g.interval.high):"—");
      if(g.interval_reason)fold(ci,"Why?",g.interval_reason);
      const slots=node(tr,"td",(g.usable??g.scored_tasks)+" / "+g.tasks);
      if(g.matched_attempts!=null)node(slots,"div",g.matched_attempts+"/"+g.before_coverage.total+" attempts paired","small");
      const p=g.adjusted_p??g.exact_p;
      node(tr,"td",p==null?"—":p.toPrecision(3)+(g.adjusted_p!=null?" Holm":""));
    }else{
      const mean=meter(tr,g.mean);
      if(g.scored_responses<g.responses||missed(g))covered(mean,g);
      node(tr,"td",percent(g.pass_rate));
      node(tr,"td",g.scored_tasks+" / "+g.tasks);node(tr,"td",answered(g));
    }
  }
  const assumptions=fold($("assumptions"),"How to read these numbers");
  node(assumptions,"p","Exploratory intervals use a deterministic 4,000-draw task bootstrap with at least 12 tasks on each side. Each fresh group needs at least two graded tasks on each side. Try thorough for mixed difficulty. Sparse, overlapping or constant samples can lack an interval. A dash means unavailable.");
  node(assumptions,"p","The two-sided exact McNemar test concerns changes in full credit for a single attempt. Category p values use Holm adjustment. A p value below 0.05 is a statistical signal under independent-pair assumptions. It does not show permanence, intent or a change to model weights. Related tasks and missing responses can distort estimates.");
  if(cmp) node(assumptions,"p","The practical threshold is "+percent(cmp.threshold)+". Compare this separately with the absolute effect. Assertion counts are never treated as independent samples.");
  if(redacted){
    const overview=table($("ops"),["Run","Planned responses","Complete","Retries","Statuses"]);
    for(const [name,r] of [["Baseline",old],["Latest",run]]){
      if(!r)continue;
      const op=r.summary.operations,tr=node(overview,"tr");
      const statuses=Object.entries(op.status).map(([k,v])=>k.replaceAll("_"," ")+" "+v).join(" · ");
      for(const v of [name,op.responses,op.status.complete||0,op.retries,statuses])node(tr,"td",v);
    }
    $("evidence").hidden=true;$("evidence-link").hidden=true;return;
  }
  const operationTable=table($("ops"),["Run","Responses","Complete","Retries","Median","p95","Output / s","Reported USD"]);
  for(const [name,r] of [["Baseline",old],["Latest",run]]){
    if(!r)continue;
    const op=r.summary.operations,tr=node(operationTable,"tr");
    for(const v of [name,op.responses,op.status.complete||0,op.retries,op.median_ms==null?"—":op.median_ms+" ms",
      op.p95_ms==null?"—":op.p95_ms+" ms",op.output_tokens_per_second?.toFixed(2)??"—",r.simulated?"Simulation":money(op)]) node(tr,"td",v);
    node($("settings"),"p",name+" · "+r.billing,"small");
    if(op.unreported&&op.charges || op.linked_billing) node($("settings"),"p","Exact total unavailable. Some attempts have no charge or may be billed separately.","bad");
    fold($("settings"),name+" usage, statuses and model identity",op);
    for(const [i,judge] of (r.summary.judging || []).entries()) {
      const j=judge.operations;
      const title=name+" judge history · "+judge.provider;
      const count=(n,what)=>n+" "+what+(n===1?"":"s");
      const requests=j.responses+j.retries,silent=requests-(j.status.complete||0);
      const unusable=judge.failed_verdicts-(silent-j.retries);
      node($("settings"),"p",[title,count(requests,"request"),...(silent?[silent+" without a complete answer"]:[]),
        ...(unusable?[count(unusable,"unusable verdict")]:[]),money(j)].join(" · "),"small");
      node($("settings"),"p",r.judge_billing[i],"small");
      fold($("settings"),title+" usage and model identity",j);
    }
    if(!redacted) fold($("settings"),name+" configuration and integrity",r.meta);
  }
  function fraction(answer) {
    const g=answer?.grade;
    if(!g||g.unscored||!g.criteria.length)return null;
    return g.criteria.reduce((v,c)=>v+c.awarded,0)/g.criteria.reduce((v,c)=>v+c.maximum,0);
  }
  // An answer that stayed the same did not get better or worse.
  const [worse,better]=cmp?.regraded_copy?["Scored lower","Scored higher"]:["Regressed","Improved"];
  // One of a pair is absent when the report holds a single kind of grade and
  // that answer has none of it.
  function entry(task,first,second,tag,pair) {
    const a=fraction(first),b=fraction(second);
    const status=b==null?(second?.waiting?"To judge":a!=null?"Newly ungraded":"Unscored"):pair && a==null?"Newly graded":pair && first.grade.method!==second.grade.method?"Method changed":
      a==null?b===1?"Pass":"Failure":a>b?worse:a<b?better:"Unchanged";
    return {task,first,second,status,tag,pair,score:b,shown:second??first};
  }
  const key=a=>a.task+"#"+a.attempt;
  const previous=new Map((old?.answers||[]).map(o=>[key(o),o]));
  const tasks=new Map(run.tasks.map(t=>[t.id,t]));
  const rows=run.answers.map(o=>{
    const t=tasks.get(o.task),pair=!!old && t.track==="replay";
    return entry(t,pair?previous.get(key(o)):null,o,"Latest",pair);
  });
  if(old){
    const oldTasks=new Map(old.tasks.map(t=>[t.id,t]));
    const present=new Set(run.answers.map(key));
    for(const answer of old.answers){
      const t=oldTasks.get(answer.task);
      if(t.track==="fresh")rows.push(entry(t,null,answer,"Baseline",false));
      else if(!present.has(key(answer)))rows.push(entry(t,answer,null,"Latest",true));
    }
  }
  const categories=[...new Set(run.tasks.map(t=>t.category))];
  for(const c of categories.sort()) node($("category"),"option",c).value=c;
  for(const s of [...new Set(run.tasks.map(t=>t.skill))].sort())node($("skill"),"option",s).value=s;
  if(!group(run,"fresh"))$("track").querySelector('[value="fresh"]').remove();
  const order=[worse,"Newly ungraded","To judge",better,"Failure","Unscored","Newly graded","Method changed","Unchanged","Pass"];
  rows.sort((a,b)=>order.indexOf(a.status)-order.indexOf(b.status));
  function diff(parent,left,right) {
    if(left==null||right==null||left===right)return;
    const a=left.split("\n"),b=right.split("\n");
    if(a.length*b.length>100000 || a.length+b.length>1200)return;
    const box=fold(parent,"Line differences");
    const pre=node(box,"pre");
    const lcs=Array.from({length:a.length+1},()=>new Uint16Array(b.length+1));
    for(let i=a.length-1;i>=0;i--)for(let j=b.length-1;j>=0;j--)
      lcs[i][j]=a[i]===b[j]?lcs[i+1][j+1]+1:Math.max(lcs[i+1][j],lcs[i][j+1]);
    let i=0,j=0;
    while(i<a.length||j<b.length){
      if(i<a.length&&j<b.length&&a[i]===b[j]){node(pre,"span","  "+a[i++]+"\n");j++;}
      else if(i<a.length&&(j===b.length||lcs[i+1][j]>=lcs[i][j+1]))node(pre,"del","− "+a[i++]);
      else node(pre,"ins","+ "+b[j++]);
    }
  }
  function answer(box,a,label) {
    const parent=node(box,"div");
    if(!a){
      node(parent,"h3",label);
      node(parent,"p","This answer has no grade by the method “"+report.method+"”, so the report leaves it out.");
      return;
    }
    const score=fraction(a);
    node(parent,"h3",label+"  ·  "+percent(score)+"  ·  "+a.grade.method);
    node(parent,"pre",a.response.raw??"No response recorded",score!=null&&score<1?"answer fail":"answer");
    if(a.grade.unscored)node(parent,"p",a.response.status==="complete"?a.unscored:"No complete answer, so no score.");
    if(a.diagnostic){
      const match=v=>v==null?"unverified":v?"match":"mismatch";
      const d=a.diagnostic;
      const content=d.content==null&&d.format!=null?"unclear":match(d.content);
      node(parent,"p","Content "+content+" · Format "+match(d.format));
      if(d.answer)node(parent,"p","Read as "+d.answer);
      node(parent,"p",d.reason,"small");
    }
    if(a.format_only)node(parent,"p","Format-only miss. Strict points are unchanged.","bad");
    for(const [i,c] of a.grade.criteria.entries()){
      const [name,why]=a.told?.[i]??[c.name,c.explanation];
      const el=node(parent,"div",null,"rule");
      node(el,"strong",c.awarded+" / "+c.maximum+"  "+name,c.awarded===c.maximum?"green":"bad");
      node(el,"p",why);
      if(c.awarded!==c.maximum)node(el,"pre","Expected  "+c.expected+"\nActual    "+c.actual);
    }
    const {raw,...rest}=a.response;
    fold(parent,"Completion and usage",rest);
    if(a.counterexample) {
      const ex=a.counterexample;
      node(parent,"p","Smallest observed failure · "+(ex.diagnostic?"diagnostic":"scored")+" case "+ex.case_number,"label");
      node(parent,"pre",JSON.stringify(ex.input)+" → expected "+ex.expected+", got "+JSON.stringify(ex.actual));
    }
    if(a.execution)fold(parent,"Execution, diagnostics and recorded tests",a.execution);
    if(a.original)fold(parent,"Original judgment",a.original);
    if(a.reviews.length)fold(parent,"Review history and supporting evidence",a.reviews);
    if(a.failed_judgments?.length)fold(parent,"Unusable judge responses (grade unchanged)",a.failed_judgments);
  }
  function render(row) {
    const {task,first,second,status,tag,pair,score,shown}=row;
    const el=node($("items"),"details",null,"item");
    const head=node(el,"summary");
    node(head,"span",status,"badge "+(status===worse||status==="Failure"?"bad":status==="Pass"||status===better?"green":""));
    // Somebody's own questions often share one category, so their words tell
    // them apart. The category stands below then.
    const kind=task.category+" / "+task.skill;
    const words=run.meta.pack?(task.prompt.split("\n").map(l=>l.trim()).find(Boolean)||"").slice(0,200):"";
    const name=node(head,"div",words||kind,"name");
    node(name,"span",(words?kind+"  ·  ":"")+task.id+"  ·  attempt "+shown.attempt+(pair?"":"  ·  "+tag)+(task.difficulty?"  ·  level "+task.difficulty:""),"small");
    node(head,"span",(pair?percent(fraction(first))+" → ":"")+percent(score),"mono");
    el.addEventListener("toggle",()=>{
      if(!el.open||el.children.length>1)return;
      const d=node(el,"div",null,"detail");
      node(d,"h3","Prompt");node(d,"pre",task.prompt);
      node(d,"h3","Expected answer");node(d,"pre",task.reference);node(d,"p",task.rationale);
      if(task.rubric?.criteria)fold(d,"Written rubric",task.rubric.criteria);
      const side=node(d,"div",null,"side");
      if(pair)answer(side,first,"Baseline");
      answer(side,second,tag);
      if(first&&second)diff(d,first.response.raw,second.response.raw);
    });
  }
  const controls=["search","track","category","method","outcome","skill"];
  function reset(){controls.forEach(id=>$(id).value="");}
  function filter(){
    const [query,track,cat,method,,skill]=controls.map(id=>$(id).value);
    const paired=rows.filter(r=>r.pair && track!=="fresh" && (!cat||r.task.category===cat) &&
      (!skill||r.task.skill===skill) && (!method||r.shown.grade.method===method));
    const canChange=paired.some(r=>fraction(r.first)!=null && fraction(r.second)!=null && r.first.grade.method===r.second.grade.method);
    const canLose=paired.some(r=>fraction(r.first)!=null && !r.second?.waiting);
    const canGain=paired.some(r=>fraction(r.first)==null && fraction(r.second)!=null);
    const choices=$("outcome");
    for(const [name,available] of [[worse,canChange],[better,canChange],["Newly ungraded",canLose],["Newly graded",canGain]]){
      const option=Array.from(choices.options).find(o=>o.value===name);
      if(available&&!option)node(choices,"option",name).value=name;
      if(!available&&option){if(choices.value===name)choices.value="";option.remove();}
    }
    $("pairing").textContent=track==="fresh"?"Fresh compares groups. Individual changes require identical Replay prompts.":
      !old?"Single snapshot. Failed answers are not evidence of regression. Export a comparison to see paired changes.":
      canChange?"Individual changes use comparable Replay attempts only. Fresh answers appear separately.":"No scored Replay pairs for this selection.";
    const outcome=choices.value;
    const filtered=rows.filter(({task,first,second,status,score,shown})=>
      (!skill||task.skill===skill)&&(!track||task.track===track)&&(!cat||task.category===cat)&&(!method||shown.grade.method===method)&&
      (!outcome||(outcome==="Failure"?score!=null&&score<1:outcome==="Unscored"?score==null:status===outcome))&&
      (!query||[task.id,task.skill,task.category,task.prompt,task.reference,first?.response.raw,second?.response.raw].some(s=>s?.toLowerCase().includes(query.toLowerCase()))));
    $("visible").textContent=filtered.length+" of "+rows.length+" evidence rows";
    $("items").replaceChildren();
    filtered.forEach(render);
  }
  controls.forEach(id=>$(id).addEventListener("input",filter));
  $("clear").onclick=()=>{reset();filter();};
  filter();
})();
