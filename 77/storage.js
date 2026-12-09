"use strict";
// Dati di PADD nel browser: la configurazione con le preferenze del menu (padd_config.json) e la
// classifica della CHALLENGE (padd_scores.json) stanno nel localStorage, con il nome del file come
// chiave (rust/game/src/platform.rs, read_text e write_text). Il testo passa per la memoria del wasm
// in UTF-8. Senza localStorage (navigazione privata, blocchi del browser) si gioca con i default e
// le preferenze durano fino alla chiusura della pagina.
// Anche l'indirizzo della pagina, per la scelta del gioco (rust/game/src/launcher.rs): PADD sta
// nella cartella del sito, PADD 77 nella sottocartella 77/, e ?go salta la scelta.

(function () {
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();

    function text(ptr, len) {
        return decoder.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }

    // valore della chiave copiato in out se ci sta; restituisce la sua lunghezza (-1 se non c'è)
    function paddws_storage_get(key_ptr, key_len, out_ptr, out_len) {
        try {
            const value = window.localStorage.getItem(text(key_ptr, key_len));
            if (value === null) {
                return -1;
            }
            const bytes = encoder.encode(value);
            if (bytes.length <= out_len) {
                new Uint8Array(wasm_memory.buffer, out_ptr, bytes.length).set(bytes);
            }
            return bytes.length;
        } catch (e) {
            return -1;
        }
    }

    function paddws_storage_set(key_ptr, key_len, value_ptr, value_len) {
        try {
            window.localStorage.setItem(text(key_ptr, key_len), text(value_ptr, value_len));
            return true;
        } catch (e) {
            console.warn("localStorage non disponibile", e);
            return false;
        }
    }

    function paddws_page_has_param(name_ptr, name_len) {
        try {
            return new URLSearchParams(location.search).has(text(name_ptr, name_len));
        } catch (e) {
            return false;
        }
    }

    // c'è la pagina dell'altro gioco (la controlla index.html prima di caricare il wasm)
    function paddws_page_other_game() {
        return window.paddws_other_game === true;
    }

    function paddws_page_open(url_ptr, url_len, replace) {
        try {
            const url = new URL(text(url_ptr, url_len), location.href);
            if (replace) {
                history.replaceState(null, "", url);
            } else {
                location.href = url.href;
            }
        } catch (e) {
            console.warn("indirizzo non aperto", e);
        }
    }

    function register_plugin(importObject) {
        importObject.env.paddws_storage_get = paddws_storage_get;
        importObject.env.paddws_storage_set = paddws_storage_set;
        importObject.env.paddws_page_has_param = paddws_page_has_param;
        importObject.env.paddws_page_open = paddws_page_open;
        importObject.env.paddws_page_other_game = paddws_page_other_game;
    }

    miniquad_add_plugin({ register_plugin, version: 1, name: "paddws_storage" });
})();
