let worker, status = "Local tactics", busy = false, plan = "", gpu = "WebGL2";
navigator.gpu?.requestAdapter({powerPreference:"high-performance"}).then(a=>{
 if(a)gpu="WebGPU  /  "+(a.info?.description || a.info?.architecture || a.info?.vendor || "GPU")
}).catch(()=>{});
export const gpu_name=()=>gpu;
export function ai_init(tier){
 worker?.terminate(); worker=null; busy=false; plan=""; status="Local tactics";
 if(!tier)return;
 if(!navigator.gpu&&tier!==9){status="WebGPU unavailable • Local tactics";return}
 try{
 worker=new Worker(new URL("brain.js", document.baseURI),{type:"module"});
 worker.onmessage=({data})=>{
 if(data.status)status=data.status;
 if("plan" in data){busy=false;plan=data.plan}
 };
 worker.onerror=()=>{busy=false;status="AI unavailable • Local tactics";worker?.terminate();worker=null};
 status="Preparing AI";worker.postMessage({tier})
 }catch{status="Local tactics"}
}
export const ai_progress=()=>status;
export function ai_decide(request){
 const previous=plan;plan="";
 if(worker&&!busy&&status.startsWith("Ready")){busy=true;worker.postMessage({request})}
 return previous
}
