import init, { 
    add_user_submission, 
    get_event_list, 
    sync_events_to_backend, 
    connect_websocket, 
    send_websocket_message 
} from './pkg/frontend_wasm.js';

async function run() {
    await init();
    const output = document.getElementById('output');
    
    document.getElementById('submitBtn').onclick = () => {
        const text = document.getElementById('eventText').value;
        const json = add_user_submission(text);
        output.textContent = "Added event:\n" + json;
    };
    
    document.getElementById('showBtn').onclick = () => {
        const json = get_event_list();
        output.textContent = "All events:\n" + json;
    };
    
    document.getElementById('syncBtn').onclick = async () => {
        try {
            const result = await sync_events_to_backend();
            output.textContent = "Sync result:\n" + result;
        } catch (error) {
            output.textContent = "Sync error:\n" + error;
        }
    };
    
    document.getElementById('sendEventBtn').onclick = () => {
        try {
            const eventList = get_event_list();
            const events = JSON.parse(eventList);
            if (events.length > 0) {
                const latestEvent = events[events.length - 1];
                const eventJson = JSON.stringify(latestEvent);
                send_websocket_message(eventJson);
                output.textContent = "Sent latest event: " + eventJson;
            } else {
                output.textContent = "No events to send";
            }
        } catch (error) {
            output.textContent = "Send event error: " + error;
        }
    };
    
    document.getElementById('connectBtn').onclick = () => {
        const url = document.getElementById('wsUrl').value;
        try {
            connect_websocket(url);
            output.textContent = "Connecting to: " + url;
        } catch (error) {
            output.textContent = "Connection error: " + error;
        }
    };
    
    document.getElementById('sendBtn').onclick = () => {
        const message = document.getElementById('wsMessage').value;
        try {
            send_websocket_message(message);
            output.textContent = "Sent: " + message;
        } catch (error) {
            output.textContent = "Send error: " + error;
        }
    };
}

run();
