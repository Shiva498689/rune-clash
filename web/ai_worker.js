import {CreateMLCEngine, prebuiltAppConfig, deleteModelAllInfoInCache} from "@mlc-ai/web-llm";
const models=["","Qwen3-0.6B","Qwen3.5-0.8B","Qwen3.5-2B","Qwen3.5-4B"];
const update=status=>postMessage({status});
let engine;
async function load(tier){
 const adapter=await navigator.gpu.requestAdapter({powerPreference:"high-performance"});
 const tag=adapter?.features.has("shader-f16")?"16":"32";
 const id=models[tier]+"-q4f"+tag+"_1-MLC";
 if(!prebuiltAppConfig.model_list.some(m=>m.model_id===id))throw Error("Unavailable");
 engine=await CreateMLCEngine(id,{initProgressCallback:r=>update("AI brain "+Math.round(r.progress*100)+"%")},{context_window_size:1024});
 await decide({system:"Choose one. /no_think",state:"start",schema:{type:"object",properties:{p:{type:"string",enum:["9-0"]}},required:["p"]}});
 update("Ready • "+models[tier]);
}
async function decide({system,state,schema}){
 const result=await engine.chat.completions.create({messages:[{role:"system",content:system},{role:"user",content:state}],temperature:0.6,max_tokens:48,extra_body:{enable_thinking:false},response_format:{type:"json_object",schema:JSON.stringify(schema)}});
 return JSON.parse(result.choices[0].message.content).p
}
onmessage=async({data})=>{
 try{
 if(data.tier===9){
 for(const m of models.slice(1))for(const bits of [16,32])await deleteModelAllInfoInCache(m+"-q4f"+bits+"_1-MLC");
 update("Model cache cleared");return
 }
 if(data.tier){try{await load(data.tier)}catch(e){if(data.tier===1)throw e;await engine?.unload();await load(data.tier-1)}}
 else postMessage({plan:await decide(JSON.parse(data.request))})
 }catch{update("AI unavailable • Local tactics");postMessage({plan:""})}
}
