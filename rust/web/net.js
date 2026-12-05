"use strict";
// Partita online di PADD WS nel browser: il collegamento diretto tra i due giocatori (WebRTC), che
// il gioco usa da rust/game/src/online.rs. Il server di signaling (matchbox_server) serve solo a
// far incontrare i due di una stanza: gli si parla in WebSocket con il suo protocollo JSON
// (IdAssigned, NewPeer, PeerLeft, Signal), poi i dati della partita passano da un browser
// all'altro su due canali:
//   0  ordinato e affidabile: accordi prima della partita;
//   1  senza ordine e senza ritrasmissioni: i comandi, un pacchetto a frame.
// Le stanze pubbliche si annunciano al servizio dell'elenco (HTTP) finché aspettano l'altro
// giocatore, e da lì si legge chi sta aspettando.
// Chi era già nella stanza (riceve NewPeer) è l'host e fa l'offerta; l'altro risponde. Il gioco
// non riceve chiamate: chiede lo stato e i pacchetti arrivati a ogni frame.

(function () {
    // stati per il gioco (LinkState in online.rs)
    const IDLE = 0, SIGNALING = 1, WAITING = 2, NEGOTIATING = 3, CONNECTED = 4;
    const NO_SERVER = -1, NO_LINK = -2, ROOM_FULL = -3, PEER_LEFT = -4;
    const HOST = 1, GUEST = 2;
    // secondi per collegarsi all'altro una volta trovato, e tra due messaggi al server perché il
    // WebSocket non venga chiuso per inattività
    const LINK_TIMEOUT = 20, KEEP_ALIVE = 10;
    // pacchetti in attesa di essere letti dal gioco, per canale: oltre, si buttano i più vecchi
    const MAX_QUEUE = 256;

    const decoder = new TextDecoder();
    let state = IDLE, role = 0;
    let ws = null, pc = null, peer = null;
    let channels = [], queues = [[], []];
    let candidates = [], described = false;
    let timers = [];

    function text(ptr, len) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }

    function fail(code) {
        // il primo errore resta: quelli dopo sono conseguenze
        if (state >= 0) {
            state = code;
        }
    }

    // --- elenco delle stanze pubbliche
    // annuncio in corso: indirizzo del servizio e parametri della stanza
    let listing = null;
    // ultimo elenco letto (una riga per stanza) o errore, finché il gioco non lo prende
    let rooms_text = null, rooms_failed = false, rooms_busy = false;
    // secondi tra due annunci della stessa stanza (il servizio la toglie dopo 20 senza)
    const ANNOUNCE = 5;

    function post(url) {
        // keepalive: parte anche mentre la pagina si chiude
        fetch(url, { method: "POST", keepalive: true }).catch(() => {});
    }

    // la stanza resta nell'elenco finché si aspetta da soli: poi la si toglie
    function announce() {
        if (!listing) {
            return;
        }
        if (state === SIGNALING || state === WAITING) {
            post(listing.base + "?" + listing.query);
            listing.timer = setTimeout(announce, ANNOUNCE * 1000);
        } else {
            unlist();
        }
    }

    function unlist() {
        if (listing) {
            clearTimeout(listing.timer);
            post(listing.base + "/close?" + listing.query);
            listing = null;
        }
    }

    window.addEventListener("pagehide", unlist);

    function close() {
        unlist();
        timers.forEach(clearTimeout);
        timers = [];
        for (const c of channels) {
            c.onopen = c.onclose = c.onmessage = null;
            try { c.close(); } catch (e) { /* già chiuso */ }
        }
        if (pc) {
            pc.onicecandidate = pc.onconnectionstatechange = null;
            try { pc.close(); } catch (e) { /* già chiuso */ }
        }
        if (ws) {
            ws.onopen = ws.onclose = ws.onerror = ws.onmessage = null;
            try { ws.close(); } catch (e) { /* già chiuso */ }
        }
        ws = pc = peer = null;
        channels = [];
        queues = [[], []];
        candidates = [];
        described = false;
        role = 0;
    }

    function signal(data) {
        if (ws && ws.readyState === WebSocket.OPEN && peer) {
            ws.send(JSON.stringify({ Signal: { receiver: peer, data } }));
        }
    }

    function start_link(ice, id, as) {
        peer = id;
        role = as;
        state = NEGOTIATING;
        // l'altro è arrivato: la stanza esce subito dall'elenco
        unlist();
        pc = new RTCPeerConnection({ iceServers: ice });
        pc.onicecandidate = (e) => {
            if (e.candidate) {
                signal({ IceCandidate: JSON.stringify(e.candidate.toJSON()) });
            }
        };
        pc.onconnectionstatechange = () => {
            if (pc && (pc.connectionState === "failed" || pc.connectionState === "closed")) {
                fail(state === CONNECTED ? PEER_LEFT : NO_LINK);
            }
        };
        const options = [
            { negotiated: true, id: 0, ordered: true },
            { negotiated: true, id: 1, ordered: false, maxRetransmits: 0 },
        ];
        channels = options.map((o, i) => {
            const c = pc.createDataChannel("paddws" + i, o);
            c.binaryType = "arraybuffer";
            c.onopen = () => {
                if (state === NEGOTIATING && channels.every((x) => x.readyState === "open")) {
                    state = CONNECTED;
                    // la stanza non serve più: il server si lascia
                    if (ws) {
                        ws.onclose = ws.onerror = null;
                        ws.close();
                        ws = null;
                    }
                }
            };
            c.onclose = () => fail(state === CONNECTED ? PEER_LEFT : NO_LINK);
            c.onmessage = (e) => {
                const q = queues[i];
                q.push(new Uint8Array(e.data));
                if (q.length > MAX_QUEUE) {
                    q.shift();
                }
            };
            return c;
        });
        timers.push(setTimeout(() => {
            if (state === NEGOTIATING) {
                fail(NO_LINK);
            }
        }, LINK_TIMEOUT * 1000));
    }

    async function describe(description) {
        await pc.setRemoteDescription(description);
        described = true;
        for (const c of candidates.splice(0)) {
            await pc.addIceCandidate(c);
        }
    }

    async function on_signal(ice, sender, data) {
        if (data.Full) {
            fail(ROOM_FULL);
        } else if (data.Offer !== undefined) {
            if (peer) {
                return; // già in trattativa con un altro
            }
            start_link(ice, sender, GUEST);
            await describe({ type: "offer", sdp: data.Offer });
            await pc.setLocalDescription(await pc.createAnswer());
            signal({ Answer: pc.localDescription.sdp });
        } else if (sender !== peer || !pc) {
            return;
        } else if (data.Answer !== undefined) {
            await describe({ type: "answer", sdp: data.Answer });
        } else if (data.IceCandidate !== undefined) {
            const candidate = JSON.parse(data.IceCandidate);
            if (described) {
                await pc.addIceCandidate(candidate);
            } else {
                candidates.push(candidate);
            }
        }
    }

    async function on_message(ice, message) {
        if (message.IdAssigned !== undefined) {
            state = WAITING;
        } else if (message.NewPeer !== undefined) {
            if (peer) {
                // la stanza è per due: a chi arriva dopo lo si dice
                ws.send(JSON.stringify({ Signal: { receiver: message.NewPeer, data: { Full: true } } }));
                return;
            }
            start_link(ice, message.NewPeer, HOST);
            await pc.setLocalDescription(await pc.createOffer());
            signal({ Offer: pc.localDescription.sdp });
        } else if (message.PeerLeft !== undefined) {
            if (message.PeerLeft === peer) {
                fail(PEER_LEFT);
            }
        } else if (message.Signal !== undefined) {
            await on_signal(ice, message.Signal.sender, message.Signal.data);
        }
    }

    // Entra nella stanza: `url` è l'indirizzo WebSocket del server con il nome della stanza,
    // `ice` l'elenco dei server STUN/TURN in JSON (iceServers di RTCPeerConnection).
    function open(url, ice_json) {
        close();
        state = SIGNALING;
        let ice;
        try {
            ice = JSON.parse(ice_json);
            ws = new WebSocket(url);
        } catch (e) {
            console.warn("partita online: indirizzo non valido", e);
            state = NO_SERVER;
            return;
        }
        const socket = ws;
        const keep_alive = () => {
            if (ws === socket && socket.readyState === WebSocket.OPEN) {
                socket.send(JSON.stringify("KeepAlive"));
                timers.push(setTimeout(keep_alive, KEEP_ALIVE * 1000));
            }
        };
        socket.onopen = () => timers.push(setTimeout(keep_alive, KEEP_ALIVE * 1000));
        socket.onerror = () => fail(NO_SERVER);
        socket.onclose = () => {
            // a collegamento fatto il server non serve più
            if (state !== CONNECTED) {
                fail(state === NEGOTIATING ? NO_LINK : NO_SERVER);
            }
        };
        socket.onmessage = (e) => {
            let message;
            try {
                message = JSON.parse(e.data);
            } catch (err) {
                return;
            }
            on_message(ice, message).catch((err) => {
                console.warn("partita online: trattativa fallita", err);
                fail(NO_LINK);
            });
        };
    }

    function paddws_net_open(url_ptr, url_len, ice_ptr, ice_len) {
        open(text(url_ptr, url_len), text(ice_ptr, ice_len));
    }

    function paddws_net_close() {
        close();
        state = IDLE;
    }

    function paddws_net_state() {
        return state;
    }

    function paddws_net_role() {
        return role;
    }

    function paddws_net_send(channel, ptr, len) {
        const c = channels[channel];
        if (state !== CONNECTED || !c || c.readyState !== "open") {
            return false;
        }
        try {
            // una copia: la memoria del wasm può spostarsi
            c.send(new Uint8Array(wasm_memory.buffer, ptr, len).slice());
            return true;
        } catch (e) {
            return false;
        }
    }

    // prossimo pacchetto del canale copiato in out: la sua lunghezza, -1 se non ce ne sono; uno
    // più lungo di out_len si butta (il gioco non ne manda)
    function paddws_net_recv(channel, out_ptr, out_len) {
        const q = queues[channel];
        while (q && q.length > 0) {
            const bytes = q.shift();
            if (bytes.length <= out_len) {
                new Uint8Array(wasm_memory.buffer, out_ptr, bytes.length).set(bytes);
                return bytes.length;
            }
        }
        return -1;
    }

    // codice della stanza nell'indirizzo della pagina (?room=ABCD) copiato in out: la sua
    // lunghezza, -1 se non c'è
    function paddws_net_linked_room(out_ptr, out_len) {
        let code = null;
        try {
            code = new URLSearchParams(location.search).get("room");
        } catch (e) { /* indirizzo senza parametri leggibili */ }
        if (!code) {
            return -1;
        }
        const bytes = new TextEncoder().encode(code);
        if (bytes.length > out_len) {
            return -1;
        }
        new Uint8Array(wasm_memory.buffer, out_ptr, bytes.length).set(bytes);
        return bytes.length;
    }

    // mette il codice della stanza nell'indirizzo della pagina, senza ricaricarla: così il link
    // si può mandare all'altro giocatore; vuoto lo toglie
    function paddws_net_share_room(ptr, len) {
        try {
            const url = new URL(location.href);
            if (len > 0) {
                url.searchParams.set("room", text(ptr, len));
            } else {
                url.searchParams.delete("room");
            }
            history.replaceState(null, "", url);
        } catch (e) { /* pagina aperta da file o in una cornice: resta il codice a schermo */ }
    }

    // annuncia la stanza aperta al servizio dell'elenco: `base` è il suo indirizzo, `query` i
    // parametri della stanza (codice, chiave, protocollo, alias, nome, nazione)
    function paddws_net_announce(base_ptr, base_len, query_ptr, query_len) {
        unlist();
        listing = { base: text(base_ptr, base_len), query: text(query_ptr, query_len), timer: null };
        announce();
    }

    // chiede l'elenco delle stanze in attesa (una richiesta alla volta)
    function paddws_net_rooms_fetch(url_ptr, url_len) {
        if (rooms_busy) {
            return;
        }
        rooms_busy = true;
        fetch(text(url_ptr, url_len), { cache: "no-store" })
            .then((r) => (r.ok ? r.text() : Promise.reject(r.status)))
            // una riga per stanza, con i campi separati da |: al gioco basta dividerla
            .then((t) => {
                rooms_text = JSON.parse(t).rooms
                    .map((r) => [r.code, r.alias, r.name, r.flag, r.age].join("|"))
                    .join("\n");
            })
            .catch(() => { rooms_failed = true; })
            .finally(() => { rooms_busy = false; });
    }

    // l'elenco arrivato, copiato in out: la sua lunghezza; -1 se non è arrivato niente di nuovo,
    // -2 se il servizio non ha risposto
    function paddws_net_rooms_take(out_ptr, out_len) {
        if (rooms_failed) {
            rooms_failed = false;
            return -2;
        }
        if (rooms_text === null) {
            return -1;
        }
        const bytes = new TextEncoder().encode(rooms_text);
        rooms_text = null;
        if (bytes.length > out_len) {
            return -2;
        }
        new Uint8Array(wasm_memory.buffer, out_ptr, bytes.length).set(bytes);
        return bytes.length;
    }

    // nazione da cui ci si collega, chiesta al servizio dell'elenco (che la deduce dall'indirizzo
    // di rete): la sigla quando arriva, null finché non si sa
    let where = null;

    function paddws_net_where_fetch(url_ptr, url_len) {
        fetch(text(url_ptr, url_len), { cache: "no-store" })
            .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
            .then((j) => { where = /^[A-Z]{2}$/.test(j.country) ? j.country : null; })
            .catch(() => {});
    }

    // la sigla arrivata copiata in out: 2, o -1 se non c'è (ancora)
    function paddws_net_where_take(out_ptr, out_len) {
        if (!where || out_len < 2) {
            return -1;
        }
        new Uint8Array(wasm_memory.buffer, out_ptr, 2).set([where.charCodeAt(0), where.charCodeAt(1)]);
        where = null;
        return 2;
    }

    // nazione della lingua del browser (it-IT -> IT) copiata in out: 2, o -1 se non c'è
    function paddws_net_region(out_ptr, out_len) {
        let region = "";
        try {
            region = new Intl.Locale(navigator.language).maximize().region || "";
        } catch (e) { /* browser senza Intl.Locale */ }
        if (!/^[A-Z]{2}$/.test(region) || out_len < 2) {
            return -1;
        }
        new Uint8Array(wasm_memory.buffer, out_ptr, 2).set([region.charCodeAt(0), region.charCodeAt(1)]);
        return 2;
    }

    function register_plugin(importObject) {
        importObject.env.paddws_net_open = paddws_net_open;
        importObject.env.paddws_net_close = paddws_net_close;
        importObject.env.paddws_net_state = paddws_net_state;
        importObject.env.paddws_net_role = paddws_net_role;
        importObject.env.paddws_net_send = paddws_net_send;
        importObject.env.paddws_net_recv = paddws_net_recv;
        importObject.env.paddws_net_linked_room = paddws_net_linked_room;
        importObject.env.paddws_net_share_room = paddws_net_share_room;
        importObject.env.paddws_net_announce = paddws_net_announce;
        importObject.env.paddws_net_rooms_fetch = paddws_net_rooms_fetch;
        importObject.env.paddws_net_rooms_take = paddws_net_rooms_take;
        importObject.env.paddws_net_region = paddws_net_region;
        importObject.env.paddws_net_where_fetch = paddws_net_where_fetch;
        importObject.env.paddws_net_where_take = paddws_net_where_take;
    }

    miniquad_add_plugin({ register_plugin, version: 1, name: "paddws_net" });
})();
