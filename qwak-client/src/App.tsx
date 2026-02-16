import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

function App() {
  const [msg, setMsg] = useState("Loading...");

  useEffect(() => {
    invoke<string>("greet_core")
      .then(setMsg)
      .catch(console.error);
  }, []);

  return (
    <div className="flex h-screen bg-gray-900 text-white font-sans overflow-hidden">
      {/* Server Rail */}
      <div className="w-16 bg-gray-950 flex flex-col items-center py-3 space-y-4 border-r border-gray-800">
        <div className="w-12 h-12 bg-indigo-500 rounded-2xl flex items-center justify-center cursor-pointer hover:rounded-xl transition-all duration-200">
          <span className="text-xl font-bold">Q</span>
        </div>
        <div className="w-8 h-0.5 bg-gray-800 rounded-full"></div>
        <div className="w-12 h-12 bg-gray-800 rounded-3xl flex items-center justify-center cursor-pointer hover:rounded-xl hover:bg-indigo-500 transition-all duration-200">
          <span className="text-xl font-bold">+</span>
        </div>
      </div>

      {/* Channel Sidebar */}
      <div className="w-60 bg-gray-900 flex flex-col border-r border-gray-800">
        <div className="h-12 flex items-center px-4 shadow-sm border-b border-gray-800 font-bold">
          Qwak P2P
        </div>
        <div className="flex-1 overflow-y-auto p-2 space-y-1">
          <div className="text-xs font-semibold text-gray-400 uppercase px-2 mb-1 mt-2">Text Channels</div>
          <div className="px-2 py-1 bg-gray-800 rounded text-gray-100 cursor-pointer"># general</div>
          <div className="px-2 py-1 text-gray-400 hover:bg-gray-800 hover:text-gray-100 rounded cursor-pointer transition-colors"># support</div>
          
          <div className="text-xs font-semibold text-gray-400 uppercase px-2 mb-1 mt-4">Voice Channels</div>
          <div className="px-2 py-1 text-gray-400 hover:bg-gray-800 hover:text-gray-100 rounded cursor-pointer transition-colors flex items-center">
            <span className="mr-2">🔊</span> Lounge
          </div>
        </div>
        <div className="h-14 bg-gray-950 flex items-center px-2 space-x-2">
          <div className="w-8 h-8 bg-indigo-500 rounded-full"></div>
          <div className="flex-1 min-w-0">
            <div className="text-sm font-bold truncate">User</div>
            <div className="text-xs text-gray-400 truncate">#0001</div>
          </div>
        </div>
      </div>

      {/* Main Content */}
      <div className="flex-1 flex flex-col bg-gray-800">
        <div className="h-12 flex items-center px-4 shadow-sm border-b border-gray-700 font-bold">
          # general
        </div>
        <div className="flex-1 overflow-y-auto p-4 space-y-4">
          <div className="flex items-start space-x-3">
            <div className="w-10 h-10 bg-indigo-500 rounded-full mt-1"></div>
            <div>
              <div className="flex items-baseline space-x-2">
                <span className="font-bold text-indigo-400">System</span>
                <span className="text-xs text-gray-500">Today at 10:51 PM</span>
              </div>
              <p className="text-gray-100">{msg}</p>
            </div>
          </div>
        </div>
        <div className="p-4">
          <div className="bg-gray-700 rounded-lg px-4 py-2">
            <input 
              type="text" 
              placeholder="Message #general" 
              className="bg-transparent w-full outline-none text-gray-100"
            />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;
