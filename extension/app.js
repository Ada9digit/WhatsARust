const $=id=>document.getElementById(id);
const launch=$("open-whatsapp"),status=$("launch-status"),topmost=$("topmost");
const privacyInputs=[...document.querySelectorAll("[data-privacy]")];
const PRIVACY_KEY="whatsarustPrivacySettings";
const privacyDefaults={contactNames:false,contactPhotos:false,media:false,messagePreview:false,inChatMessages:false};
function nativeStatus(connected){$("native-state").textContent=connected?"Connected":"Unavailable";$("native-state").classList.toggle("connected",connected);$("native-description").textContent=connected?"Windows helper is active.":"Install the Windows helper to enable WhatsApp Always on Top.";topmost.disabled=!connected}
const send=message=>chrome.runtime.sendMessage(message);
function renderPrivacy(settings){
  const active=Object.values(settings).filter(Boolean).length;
  for(const input of privacyInputs)input.checked=Boolean(settings[input.dataset.privacy]);
  $("privacy-status").textContent=active?active+" of 5 privacy filters enabled.":"Privacy settings are off.";
}
let privacySave=Promise.resolve();
async function savePrivacy(){
  const settings=Object.fromEntries(privacyInputs.map(input=>[input.dataset.privacy,input.checked]));
  renderPrivacy(settings);
  privacySave=privacySave.then(()=>chrome.storage.local.set({[PRIVACY_KEY]:settings}));
  try{await privacySave}catch(error){$("privacy-status").textContent="Could not save privacy settings.";status.textContent=error.message||"Storage error."}
}
for(const input of privacyInputs)input.addEventListener("change",savePrivacy);
launch.addEventListener("click",async()=>{launch.disabled=true;status.textContent="Opening WhatsApp Web…";try{const result=await send({type:"open-whatsapp"});if(!result?.ok)throw new Error(result?.error||"Unable to open WhatsApp Web.");status.textContent="WhatsApp Web opened in a separate browser window."}catch(error){status.textContent=error.message||"Unable to open WhatsApp Web."}finally{launch.disabled=false}});
topmost.addEventListener("change",async()=>{try{const result=await send({type:"native-topmost",enabled:topmost.checked});if(!result?.connected){topmost.checked=false;status.textContent="Native helper unavailable. Install it and restart the browser."}else await chrome.storage.local.set({whatsarustTopmost:topmost.checked})}catch{topmost.checked=false;status.textContent="Could not contact the Windows helper."}});
$("minimize").addEventListener("click",async()=>{const win=await chrome.windows.getCurrent();if(Number.isInteger(win.id))await chrome.windows.update(win.id,{state:"minimized"})});
$("close").addEventListener("click",async()=>{const win=await chrome.windows.getCurrent();if(Number.isInteger(win.id))await chrome.windows.remove(win.id)});
chrome.runtime.onMessage.addListener(message=>{if(message?.type==="native-status")nativeStatus(Boolean(message.connected))});
(async()=>{try{const result=await send({type:"get-status"});nativeStatus(Boolean(result?.nativeConnected));const saved=await chrome.storage.local.get(["whatsarustTopmost",PRIVACY_KEY]);topmost.checked=Boolean(saved.whatsarustTopmost);renderPrivacy({...privacyDefaults,...(saved[PRIVACY_KEY]||{})});if(topmost.checked&&result?.nativeConnected)await send({type:"native-topmost",enabled:true})}catch{nativeStatus(false);renderPrivacy(privacyDefaults)}})();

chrome.storage.onChanged.addListener((changes,area)=>{
  if(area==="local"&&changes.whatsarustTopmost)topmost.checked=Boolean(changes.whatsarustTopmost.newValue);
});
