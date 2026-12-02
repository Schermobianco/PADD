PADD WS - web version (browser, Android and iOS phones and tablets)
(in italiano: LEGGIMI.txt)

The game must be opened from a web server: with a double click on index.html the browser does not
load paddws.wasm. The simplest way, with Python installed, inside this folder:

    python -m http.server 8080

then in the browser http://localhost:8080 (from the PC) or http://<PC address>:8080 from a phone
on the same Wi-Fi network (the firewall must let port 8080 through). To stop the server: Ctrl+C.

The folder can also be uploaded as it is to any static site hosting (GitHub Pages, Netlify, your
own web space): nothing else is needed.

From an https site (or from http://localhost) the game installs as an app and also starts
offline: install.html has the button to install it and explains how to do it on iPhone and iPad.
From the local network over http (http://<PC address>:8080) the browser does not allow it: there
you can only play.

On a phone you play in landscape: the paddle follows your finger, a second finger dashes forward,
in NEXT a tap on a capsule in the reserve uses the bonus, at the top centre the pause (the symbol
at the top of the line), in CHALLENGE a finger held behind the CPU paddle brings in the
challenger. On Android and iPad the first touch goes full screen; on iPhone full screen comes
with Share -> Add to Home Screen.

On a computer gamepads and USB arcade sticks work too (the first one on the left, the second on
the right): the browser shows them after one of their buttons is pressed and only on secure pages
(https, or http://localhost from the PC itself). The menu preferences and the high scores stay in
the browser (localStorage).
