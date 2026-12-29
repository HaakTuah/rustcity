(() => {
  "use strict";
  const $ = id => document.getElementById(id);
  const [floor,[fee,meal,wage],square,strip,groupTotals] = JSON.parse($("story").textContent);
  const towns=[square,strip];
  let histories,normal,collective;
  const week = 7 * 1440, dawn = 1770;
  const start = 405;
  const times = [];
  for (let t=start; t<=1260; t+=t<540?1:15) times.push(t);
  times.push(dawn,week);
  const pad = n => String(n).padStart(2,"0");
  const stamp = t => pad(Math.floor((t%1440)/60)) + ":" + pad(t%60);
  const price = cents => (cents/100).toFixed(2) + " kr";
  const number = n => String(n).padStart(3,"0");
  const signed = amount => (amount>0?"+":"")+price(amount);
  let house = 130, minute = start, choice = null, bike = false;
  const path = (priority=choice,ride=bike) => Number(priority) + 2*Number(ride);
  const log = (h,id) => histories[id][h] || normal[h];
  const snapshot = (h,id,t) => log(h,id).findLast(row => row[0]<=t);
  const paid = row => row[3][15]+row[4][15];
  const here = (id=path(),t=minute) => snapshot(house,id,t);
  const label = id => (id%2?"On time":"Talk") + (id>=2?" · bike":" · walk");
  const delta = (id,t) => snapshot(id,path(choice,true),t)[1]-snapshot(id,path(choice,false),t)[1];
  function member(row,riding) {
    const [phase,left,action,cell,remaining,hunger,wash,social,warmth,trust,meetings,
      breakfasts,showers,delays,departure,paid,denied,job,priority,meals,commute,travel] = row;
    return {phase,left,action,cell,remaining,hunger,wash,social,warmth,trust,meetings,
      breakfasts,showers,delays,departure,paid,denied,job,priority,meals,commute,travel,riding};
  }

  function chooseTown() {
    histories=towns[Number($("world").value)];
    normal=histories[0];
    collective=groupTotals[Number($("world").value)];
    reportTown();
    $("affected").replaceChildren();
    normal.forEach((_,h)=>{
      const counts=histories.map((_,id)=>paid(snapshot(h,id,week)));
      if (new Set(counts).size===1) return;
      const button=document.createElement("button");
      button.value=h;
      button.textContent=number(h);
      button.onclick=()=>{house=h;display();};
      $("affected").append(button);
    });
  }

  function arrange() {
    chooseTown();
    $("home").replaceChildren(...normal.map((_,i)=>new Option(number(i),i)));
    $("minute").max=times.length-1;
    const ns="http://www.w3.org/2000/svg";
    floor.forEach((row,y) => row.forEach((walk,x) => {
      if (!walk) return;
      const tile=document.createElementNS(ns,"rect");
      const surface=y<3 && (x<4 || x>=8) ? "url(#tile)" : "url(#boards)";
      for (const [key,value] of Object.entries({
        x:x*50, y:y*50, width:50.5, height:50.5, fill:surface
      })) tile.setAttribute(key,value);
      $("layout").append(tile);
    }));
  }

  function state(p) {
    if (minute===week) return p.paid+" paid · "+p.denied+" denied";
    if (p.phase===1) return p.riding?"Cycling to work":"Walking to work";
    if (p.phase===2) return "On shift";
    if (p.phase===3) {
      if (p.denied) return p.riding?"Turned away · cycling home":"Turned away · walking home";
      return p.riding?"Cycling home":"Walking home";
    }
    if (minute>=1440) return "Home · next morning";
    if (p.action===6) return p.paid ? "Home · paid 63 kr" : "Home · no shift";
    const what=["At home","Packing","Showering","Cooking","Talking","Ready to leave"][p.action];
    return what+(p.remaining ? " · "+p.remaining+" min left" : "");
  }

  function journey(p,i) {
    const item=document.createElement("article");
    item.className="journey";
    const letter=i===0?"A":"B";
    const title=document.createElement("h2");
    title.textContent=letter+" · "+(p.riding?"Bike":"Walk")+" to job "+number(p.job);
    const line=document.createElement("div");
    line.className="route";
    // Only the display interpolates. Arrival and payment wait for the recorded tick.
    const remaining=p.left*15-minute%15;
    const distance=p.phase===1 ? 1-remaining/p.commute :
      p.phase===3 ? remaining/p.commute : p.phase===2 ? 1 : 0;
    const marker=document.createElement("span");
    marker.className="icon";
    marker.textContent=letter;
    marker.style.left=(100*distance)+"%";
    line.append(marker);
    const times=document.createElement("div");
    times.className="times";
    const home=document.createElement("span"),work=document.createElement("span");
    home.textContent="Left "+stamp(p.departure);
    work.textContent=(p.phase===1?"Due ":"Arrived ")+stamp(p.departure+p.commute);
    times.append(home,work);
    const status=document.createElement("strong");
    status.textContent=state(p)+(p.phase?" · "+remaining+" min left":"");
    item.append(title,times,line,status);
    return item;
  }

  function showRoom(a,b) {
    const people=[a,b];
    const atHome=p=>!p.phase && p.action!==6;
    people.forEach((p,k)=>{
      const token=$("agent"+k);
      token.setAttribute("visibility",atHome(p)?"visible":"hidden");
      token.setAttribute("transform","translate("+(25+p.cell%13*50)+" "+(25+Math.floor(p.cell/13)*50)+")");
    });
    $("mapTitle").textContent="Home "+number(house);
    const indoors=people.some(atHome);
    $("flat").toggleAttribute("hidden",!indoors);
    $("fixtures").hidden=!indoors;
    $("trips").hidden=indoors;
    if (!indoors) $("trips").replaceChildren(...people.map(journey));
    $("mapHint").textContent=indoors ? (minute>=1440?"A new day":"Getting ready") : "Today’s journeys";
    $("planTitle").textContent="Home "+number(house)+". A is "+state(a)+". B is "+state(b)+".";
    [["shower",2,"Shower"],["stove",3,"Stove"]].forEach(([id,act,label])=>{
      const holder=people.findIndex(p=>p.action===act);
      $(id).textContent=label+(holder<0?" free":" · "+(holder===0?"A":"B")+" only");
      $(id).classList.toggle("taken",holder>=0);
    });
  }

  function person(p,i) {
    const block=document.createElement("article");
    block.className="person";
    const letter=i===0?"A":"B";
    const prep=minute<1440 && !p.phase && p.action!==6;
    const trip=prep ? "Leave at "+stamp(p.departure) : "Job "+number(p.job);
    const spent=(p.meals*meal/100).toFixed(2);
    const progress=minute===week ? p.meals+" meals · "+p.travel+" min travelling"
      : minute>=1440 ? "Yesterday · "+p.paid+" paid · "+p.denied+" denied"
      : prep ? "Breakfast "+(p.breakfasts?"done":"pending")+" · Shower "+(p.showers?"done":"pending")
      : "Food "+spent+" kr · "+p.paid+" paid · "+p.denied+" denied";
    const mode=(p.riding?"Bike":"Walk")+" "+p.commute+" min";
    const need=(prep || minute>=1260) ? "Hunger "+p.hunger+" · Wash need "+p.wash+" · Social need "+p.social : "";
    block.innerHTML='<div class="row"><div class="who"><span class="icon">'+letter+'</span>Resident '+
      (2*house+i)+'</div><strong>'+state(p)+'</strong></div><div class="small need">'+trip+" · "+(minute<1440?mode+" · ":"")+progress+
      (need?"<br>"+need:"")+'</div><div class="relation">'+letter+" → "+(i?"A":"B")+" &nbsp; Warmth "+p.warmth+
      " · Trust "+p.trust+" · Talks "+p.meetings+"</div>";
    return block;
  }

  function weekly(a,b) {
    if (minute===week) {
      if (house!==130) return ["A week in "+number(house),
        "A and B worked "+(a.paid+b.paid)+" shifts. Compare the four closing balances below or visit another affected home."];
      const extra=paid(here(path(choice,true)))-paid(here(path(choice,false)));
      return ["At the end of the week","Compared with walking, buying gives home 130 "+(extra===1?"one extra shift from 080. ":extra+" extra shifts from other homes. ")+
        (a.meetings?"Both still remember the talk.":"A and B missed their talk.")];
    }
    return ["The next morning",
      "Wages and food carry over. "+(house===130 ?
        (a.meetings?"Both remember yesterday’s conversation. Their trust scores differ.":"A and B start the day with no shared conversation on record.")
        :"Compare yesterday’s pay and today’s balance below.")];
  }

  function evening(a) {
    if (house!==130 && house!==80) return ["The evening ledger",
      "This home had the same first day in all four histories. Try 130 to compare the cost of the plan."];
    const [,,,worker]=snapshot(130,path(),minute);
    const arrival=log(130,path()).find(row=>row[3][0]===2 || row[3][0]===3)[0];
    if (histories===strip) {
      if (house===80) return ["No place left","Resident 160 arrived at 09:30, after the last two places went at 08:45. This home earns the same today in all four histories."];
      return ["Both earned a shift","A arrived at "+stamp(arrival)+". Even the walk after talking gets A there in time. Buying saves time and costs 45 kr today."];
    }
    if (house===80) return ["The other side of the shift",worker[15]?
      "Resident 260 started at "+stamp(arrival)+". At 08:45 resident 160 lost a tie for the last place and missed a 63 kr wage.":
      "Resident 160 and resident 260 both arrived at 08:45. The tie went to 160, earning this home another 63 kr."];
    return ["One place at work",worker[15]?
      "A arrived at "+stamp(arrival)+" and earned a shift. Talking and walking would have given that wage to 080. "+(a.meetings?"A and B kept their conversation.":"A and B gave up their conversation."):
      "A arrived at 08:45. Three people arrived together for two places. A lost out but both A and B remember the conversation."];
  }

  function narrative(a,b,race) {
    if (choice===null) {
      if (house!==130) return ["Just visiting","Everyone is still at 06:45. Return to 130 for the decision."];
      return ["Six minutes together","B has eaten. A still needs breakfast and a shower before leaving at 07:15. How will they travel? Can they finish their talk?"];
    }
    if (minute>=dawn) return weekly(a,b);
    if (minute===1260) return evening(a);
    if (race) return ["Two bids, one "+(race===2?"shower":"stove"),
      "Both wanted it in the same minute. "+(a.action===race?"A":"B")+" holds the reservation. "+(a.action===race?"B":"A")+" will choose again next minute."];
    if (a.action===4 && b.action===4) return ["At the table",
      "Both are here. They need "+a.remaining+" more "+(a.remaining===1?"minute":"minutes")+" together before either remembers the conversation."];
    return departure(a,b);
  }

  function departure(a,b) {
    if (house===130 && !choice && minute===411) return ["They finished the conversation","Both now remember it. A gained 7 warmth and 4 trust. B gained 6 warmth and 2 trust."];
    if (house===130 && minute===435) return choice?["Out on time","A is "+(a.riding?"cycling":"walking")+" to job 010. Six places are available to ten applicants."]:
      ["One minute short","Breakfast is still cooking. A misses the 07:15 departure and must wait for 07:30."];
    if (house===130 && choice && minute===start) return ["Putting work first","A ended the conversation before either person earned credit. Both now choose what to do."];
    if ((house===130 || house===80) && minute===525) return ["The last places at job 010",histories===strip?
      "Residents 010 and 360 took the last two places. Resident 160 is still on the way.":snapshot(130,path(),minute)[3][0]===2?
      "Five people were already working at job 010. Resident 310 got the remaining place. Resident 160 had to turn back.":
      "Four people were already working at job 010. Residents 310 and 160 started work. Resident 260 had to turn back."];
    if (house===130 && a.phase===1) return ["On the way to job 010",
      "A is "+(a.riding?"cycling":"walking")+" to work. The trip takes "+a.commute+" minutes. Ten applicants are competing for six places."];
    return activity(a,b);
  }

  function activity(a,b) {
    if (a.phase===2 || b.phase===2) return ["On the clock","A place is reserved for the shift. Wages reach the household only when eight hours of work are complete."];
    if (a.phase || b.phase || a.action===6 || b.action===6) return ["The morning continues",
      "Jobs have limited places. A full workplace sends a late applicant home without pay. Try After shift to compare pay."];
    if (a.action===3 || b.action===3) return ["Breakfast on the stove","The household pays 3.25 kr only when the meal is ready and the resident eats it."];
    if (a.action===2 || b.action===2) return ["One shower to share","Only the resident holding the shower reservation can use it. The other can choose a different task."];
    return ["Getting ready","Each person weighs hunger, hygiene, companionship and the time left before work."];
  }

  function tableRow(values,current) {
    const row=document.createElement("tr");
    if (current) {
      row.className="current";
      row.setAttribute("aria-current","true");
    }
    for (const text of values) {
      const cell=document.createElement("td");
      cell.textContent=text;
      row.append(cell);
    }
    return row;
  }

  function compare() {
    $("compareTitle").textContent="Home "+number(house)+" · choices in 130";
    $("compareBody").replaceChildren(...[0,2,1,3].map(id=>{
      const r=here(id);
      return tableRow([label(id),r[3][10],paid(r),price(r[1])],path()===id);
    }));
  }

  function wageMoves() {
    const lost=[],gained=[];
    for (let h=0;h<normal.length;h++) {
      const walk=log(h,path(choice,false)), ride=log(h,path(choice,true));
      if (walk===ride) continue;
      let previous=[0,0];
      for (let day=1;day<=7;day++) {
        const before=snapshot(h,path(choice,false),1440*day);
        const after=snapshot(h,path(choice,true),1440*day);
        for (let k=0;k<2;k++) {
          const diff=after[3+k][15]-before[3+k][15];
          if (diff===previous[k]) continue;
          const group=diff>previous[k]?gained:lost;
          group.push({day,job:after[3+k][17],id:2*h+k});
          previous[k]=diff;
        }
      }
    }
    const person=id=>number(id)+" ("+number(Math.floor(id/2))+")";
    $("moves").replaceChildren(...gained.sort((a,b)=>a.day-b.day).map(win=>{
      const from=lost.find(x=>x.job===win.job && x.day===win.day);
      const item=document.createElement("li");
      item.textContent="Day "+win.day+" · Job "+number(win.job)+" · "+person(from.id)+" → "+person(win.id);
      return item;
    }));
  }

  // These three weekly controls keep the conversation decision fixed.
  function reportTown() {
    let richer=0,paidBefore=0,paidAfter=0;
    collective.forEach(([cash,shifts],h)=>{
      const before=snapshot(h,0,week);
      if (cash>before[1]) richer++;
      paidBefore+=paid(before);
      paidAfter+=shifts;
    });
    $("allReport").textContent=richer+" of "+normal.length+" households finish with more cash than when everyone walks. "+
      "The town pays "+paidBefore+" shifts on foot and "+paidAfter+" when all buy.";
  }

  function buying(h,id) {
    const end=snapshot(h,id,week),night=snapshot(h,id,1440);
    return [end[1],paid(end),end[3][19]+end[4][19],night[3][5],night[4][5]];
  }

  function groupReport() {
    $("allCaption").textContent="Home "+number(house)+" · seven days";
    const rows=[buying(house,0),buying(house,2),collective[house]];
    $("allRows").replaceChildren(...rows.map(([cash,shifts,meals,a,b],i)=>
      tableRow([["None","Only 130","All 250"][i],shifts,meals,a+" / "+b,price(cash)],false)));
    $("allNeeds").textContent="Hunger shows A / B at the first midnight. Higher means hungrier.";
    $("food").textContent=house===71?"Return to 130":"See the missed meal in 071";
    if (house===71) $("allNeeds").textContent+=" B talks instead of cooking when everyone buys. B eats one fewer meal over the week.";
  }

  function book(a,b) {
    $("bookTitle").textContent="Home "+number(house);
    wageMoves();
    groupReport();
    let previous=0;
    $("days").replaceChildren(...Array.from({length:7},(_,i)=>{
      const row=here(path(),1440*(i+1));
      const shifts=paid(row)-previous;
      previous=paid(row);
      return tableRow([i+1,shifts,price(shifts*wage),price(row[1])],false);
    }));
    $("travel").textContent=(a.travel+b.travel)+" minutes travelling · "+price((a.meals+b.meals)*meal)+" spent on food"+
      (a.riding?" · "+price(fee)+" bike plan":"");
    for (const btn of $("affected").children) btn.setAttribute("aria-pressed",Number(btn.value)===house);
  }

  function controls() {
    const initial=choice===null;
    $("plans").hidden=$("decisions").hidden=initial && house!==130;
    $("decisions").classList.toggle("initial",initial);
    $("return").hidden=!$("decisions").hidden;
    $("talk").textContent=initial?"Stay and talk":"Talk · 130";
    $("leave").textContent=initial?"Leave on time":"On time · 130";
    $("talk").setAttribute("aria-pressed",choice===false);
    $("leave").setAttribute("aria-pressed",choice===true);
    $("walk").setAttribute("aria-pressed",!bike);
    $("bike").setAttribute("aria-pressed",bike);
    $("bikeLabel").textContent=(initial?"Buy bike":"Bike plan")+" · "+fee/100+" kr";
    if (initial) {
      const [,,,x,y]=snapshot(130,path(),start);
      $("impact").textContent="One way · A "+x[20]+" min · B "+y[20]+" min. "+
        (bike?"One payment covers both.":"The plan covers both riders.");
    } else {
      $("impact").textContent="Bike vs walk for home "+number(house)+" so far · "+signed(delta(house,minute));
    }
  }

  function timeline() {
    const closed=minute===week;
    const time=closed?"Week’s end":stamp(minute);
    $("timeline").hidden=$("comparison").hidden=choice===null;
    $("minute").value=times.indexOf(minute);
    $("minute").setAttribute("aria-valuetext",$("day").textContent+" "+time);
    $("timeLabel").textContent=time;
    $("step").disabled=minute>=dawn;
    $("eventStep").disabled=closed;
    $("step").textContent=minute<540?"+1 min":minute<1260?"+15 min":"Next day";
    $("tomorrow").disabled=minute===dawn;
    $("shift").disabled=minute===1260;
    $("week").disabled=closed;
    if (choice!==null) compare();
  }

  function display() {
    const [,cash,race,x,y,riding]=here();
    const a=member(x,riding),b=member(y,riding);
    $("home").value=house;
    $("visit").textContent=house===130?"Visit 080":"Return to 130";
    $("cash").textContent=price(cash);
    $("day").textContent=minute===week?"End of day 7":minute===dawn?"Day 2":"Day 1";
    $("clock").textContent=minute===week?"24:00":stamp(minute);
    const [title,message]=narrative(a,b,race);
    $("title").textContent=title;
    $("message").textContent=message;
    $("people").replaceChildren(person(a,0),person(b,1));
    $("everyone").hidden=$("ledger").hidden=minute!==week;
    $("room").hidden=minute===week;
    if (minute===week) book(a,b);
    else showRoom(a,b);
    controls();
    timeline();
  }

  function decide(priority) {
    if (choice===null) minute=start+1;
    choice=priority;
    display();
  }
  const visit=()=>{house=house===130?80:130;display();};
  $("return").onclick=$("visit").onclick=visit;
  $("food").onclick=()=>{house=house===71?130:71;display();};
  $("world").onchange=()=>{chooseTown();display();};
  $("home").onchange=()=>{house=Number($("home").value);display();};
  $("walk").onclick=()=>{bike=false;display();};
  $("bike").onclick=()=>{bike=true;display();};
  $("talk").onclick=()=>decide(false);
  $("leave").onclick=()=>decide(true);
  $("restart").onclick=()=>{house=130;choice=null;bike=false;minute=start;display();};
  $("shift").onclick=()=>{minute=1260;display();};
  $("tomorrow").onclick=()=>{minute=dawn;display();};
  $("week").onclick=()=>{minute=week;display();};
  $("minute").oninput=()=>{minute=times[Number($("minute").value)];display();};
  $("step").onclick=()=>{minute=times[times.indexOf(minute)+1];display();};
  function milestone(row) {
    return [row[1],row[2],...row.slice(3,5).flatMap(p=>[p[0],p[2],p[10],p[13],p[15],p[16]])].join(",");
  }
  $("eventStep").onclick=()=>{
    const now=milestone(here());
    minute=times.find(t=>t>minute && (t>=1260 || milestone(here(path(),t))!==now))||week;
    display();
  };
  arrange();
  display();
})();
