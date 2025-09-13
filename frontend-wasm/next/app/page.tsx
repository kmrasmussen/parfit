'use client';
import { useState } from 'react';
import { Button } from "@/components/ui/button"
import init, { 
    add_user_submission_local_heap, 
    get_event_list, 
    connect_websocket, 
    send_latest_event,
    request_nonstreaming_assistant_message,
    port_text_message,
} from '@/public/pkg/parfit_frontend_wasm.js';

export default function Home() {
  const [isConnected, setIsConnected] = useState(false);
  const [input, setInput] = useState('');
  const url = 'ws://localhost:8005';
  
  const connectHandler = async () => {
    try {
      console.log('trying connect', url);
      
      const initStart = performance.now();
      await init();
      const initEnd = performance.now();
      
      console.log(`WASM init took ${(initEnd - initStart).toFixed(2)}ms`);
      
      await connect_websocket(url);
      console.log('WebSocket connected successfully!');
      setIsConnected(true);
    } catch (error) {
      console.error('Connection failed:', error);
    }
  }

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    console.log(input);
    try {
      port_text_message(input);
    } catch (error) {
      console.error("Failed to send message:", error);
    }
    setInput('');
  }

  return (
    <div>
      {!isConnected && (
        <Button onClick={connectHandler} variant="outline">Connect</Button>
      )}
      
      {isConnected && (
        <>
          <p>Connected</p>
          <form onSubmit={handleSubmit}>
            <input
              type="text"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              autoFocus
            />
          </form>
        </>
      )}
    </div>
  );
}
