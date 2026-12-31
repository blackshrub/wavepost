<?php

// Notes every request in the folder REQUESTS, and answers with one event as the live stream does.
$folder = getenv('REQUESTS');
$number = count(glob("$folder/*")) + 1;
file_put_contents("$folder/.new", json_encode(['path' => $_SERVER['REQUEST_URI'], 'body' => file_get_contents('php://input'), 'headers' => getallheaders()]));
rename("$folder/.new", "$folder/$number");
echo $_SERVER['REQUEST_METHOD'] === 'GET' ? ": ready\n\ndata: {\"id\": $number, \"event\": \"message\", \"data\": {}}\n\ndata: {\"id\": " : '{}';
