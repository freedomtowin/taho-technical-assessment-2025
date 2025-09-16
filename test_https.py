import requests

payload = {
    "graph": [
        {"source": "Honolulu", "destination": "Los Angeles", "distance": 68},
        {"source": "Los Angeles", "destination": "New York", "distance": 44},
        {"source": "New York", "destination": "Heathrow London", "distance": 65}
    ],
    "query": {
        "origin": "Honolulu",
        "destination": "Heathrow London"
    }
}

response = requests.post("http://localhost:3000/shortest-path", json=payload)