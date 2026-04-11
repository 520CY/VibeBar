const http = require('http');
// Run curl synchronously against a mock node server that returns JSON
const server = http.createServer((req, res) => {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end('{"status": "approved"}');
});
server.listen(19877, () => {
    const { execSync } = require('child_process');
    try {
        const out = execSync('curl -s -X POST -d "{}" http://localhost:19877/hooks/blocking 2>/dev/null').toString();
        console.log("CURL OUTPUT JS STRING:", JSON.stringify(out));
    } finally {
        server.close();
    }
});
