import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface Peer {
  name: String;
  ip: String;
  online: boolean;
}

interface Message {
  sender: string;
  content: { type: 'Text', data: string } | { type: 'Signal', data: any };
  timestamp: number;
}

function App() {
  const [msg, setMsg] = useState("Connecting to Qwak Core...");
  const [peers, setPeers] = useState<Peer[]>([]);
  const [messages, setMessages] = useState<Message[]>([]);
  const [input, setInput] = useState("");
  const [selectedPeer, setSelectedPeer] = useState<Peer | null>(null);

  useEffect(() => {
    // Initial handshake
    invoke<string>("greet_core")
      .then(setMsg)
      .catch(console.error);

    const fetchPeers = () => {
      invoke<Peer[]>("get_peers")
        .then(setPeers)
        .catch(console.error);
    };

    fetchPeers();
    const interval = setInterval(fetchPeers, 10000);

    // Listen for incoming P2P messages
    const unlisten = listen<Message>("new-message", (event) => {
      setMessages((prev) => [...prev, event.payload]);
    });

    return () => {
      unlisten.then((f) => f());
      clearInterval(interval);
    };
  }, []);

  const sendMessage = async () => {
    if (!input || !selectedPeer) return;

    try {
      await invoke("send_p2p_message", {
        targetIp: selectedPeer.ip,
        content: input,
      });
      
      // Add own message to UI (optimistic)
      const myMsg: Message = {
        sender: "Me",
        content: { type: 'Text', data: input },
        timestamp: Date.now() / 1000
      };
      setMessages(prev => [...prev, myMsg]);
      setInput("");
    } catch (e) {
      console.error("Failed to send message:", e);
    }
  };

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

      {/* Peer/Channel Sidebar */}
      <div className="w-60 bg-gray-900 flex flex-col border-r border-gray-800">
        <div className="h-12 flex items-center px-4 shadow-sm border-b border-gray-800 font-bold">
          Qwak P2P
        </div>
        <div className="flex-1 overflow-y-auto p-2 space-y-1">
          <div className="text-xs font-semibold text-gray-400 uppercase px-2 mb-1 mt-2">Tailscale Peers</div>
          {peers.map(p => (
            <div 
              key={p.ip as string}
              onClick={() => setSelectedPeer(p)}
              className={`px-2 py-1 rounded cursor-pointer transition-colors ${selectedPeer?.ip === p.ip ? 'bg-gray-700 text-white' : 'text-gray-400 hover:bg-gray-800 hover:text-gray-100'}`}
            >
              <div className="flex items-center space-x-2">
                <span className={`w-2 h-2 rounded-full ${p.online ? 'bg-green-500' : 'bg-gray-600'}`}></span>
                <span>{p.name}</span>
              </div>
            </div>
          ))}
          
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
          {selectedPeer ? `@${selectedPeer.name}` : '# general'}
        </div>
        
        <div className="flex-1 overflow-y-auto p-4 space-y-4">
          <div className="text-xs text-gray-500 border-b border-gray-700 pb-2 mb-4">{msg}</div>
          
          {messages.filter(m => m.content.type === 'Text').map((m, i) => (
            <div key={i} className="flex items-start space-x-3">
              <div className={`w-10 h-10 rounded-full mt-1 ${m.sender === 'Me' ? 'bg-indigo-600' : 'bg-green-600'}`}></div>
              <div>
                <div className="flex items-baseline space-x-2">
                  <span className={`font-bold ${m.sender === 'Me' ? 'text-indigo-400' : 'text-green-400'}`}>{m.sender}</span>
                  <span className="text-xs text-gray-500">{new Date(m.timestamp * 1000).toLocaleTimeString()}</span>
                </div>
                <p className="text-gray-100">{m.content.type === 'Text' ? m.content.data : ''}</p>
              </div>
            </div>
          ))}
        </div>

        <div className="p-4">
          <div className="bg-gray-700 rounded-lg px-4 py-2 flex items-center">
            <input 
              type="text" 
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && sendMessage()}
              placeholder={selectedPeer ? `Message @${selectedPeer.name}` : "Select a peer to chat"} 
              disabled={!selectedPeer}
              className="bg-transparent w-full outline-none text-gray-100 placeholder-gray-500"
            />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;
