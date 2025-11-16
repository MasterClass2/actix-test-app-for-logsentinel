curl -X GET http://127.0.0.1:8080/hello
curl -X GET http://127.0.0.1:8080/hello/slow
curl -X GET http://127.0.0.1:8080/random
curl -X POST http://127.0.0.1:8080/user -H "Content-Type: application/json" -d "{\"user\":\"Eliakim\",\"action\":\"login_attempt\"}"
curl -X POST http://127.0.0.1:8080/sum -H "Content-Type: application/json" -d "{\"a\":5,\"b\":7}"
