const toggle=document.getElementById("topmost");
const status=document.getElementById("status");
const send=message=>chrome.runtime.sendMessage(message);
async function init(){
  try{
    const [runtime,saved]=await Promise.all([send({type:"get-status"}),chrome.storage.local.get("whatsarustTopmost")]);
    toggle.checked=Boolean(saved.whatsarustTopmost);
    toggle.disabled=!runtime?.nativeConnected;
    status.textContent=runtime?.nativeConnected?"Windows helper connected.":"Windows helper unavailable. Run the installer and restart the browser.";
  }catch{
    toggle.disabled=true;
    status.textContent="Cannot connect to the Windows helper.";
  }
}
toggle.addEventListener("change",async()=>{
  toggle.disabled=true;
  try{
    const result=await send({type:"native-topmost",enabled:toggle.checked});
    if(!result?.connected)throw new Error("Windows helper unavailable.");
    status.textContent=toggle.checked?"WhatsApp windows will stay on top.":"Always on Top disabled.";
  }catch(error){
    toggle.checked=false;
    status.textContent=error.message||"Could not change Always on Top.";
  }finally{toggle.disabled=false}
});
document.getElementById("open-companion").addEventListener("click",async()=>{
  try{await send({type:"open-app"});window.close()}catch{status.textContent="Could not open the dashboard."}
});
init();
