-- Made by WAHA 2026.11.1 with the engine NOWEB in an empty PostgreSQL 18 (pg_dump --inserts), the tables of the session harbour.
CREATE TABLE public.auth (
    id text NOT NULL,
    data text
);
CREATE TABLE public.chats (
    id text NOT NULL,
    "conversationTimestamp" integer,
    data text
);
CREATE TABLE public.contacts (
    id text NOT NULL,
    data text
);
CREATE TABLE public.group_member_tags (
    id text NOT NULL,
    "groupId" text,
    "memberId" text,
    data text
);
CREATE TABLE public.groups (
    id text NOT NULL,
    data text
);
CREATE TABLE public."labelAssociations" (
    id text NOT NULL,
    type text,
    "labelId" text,
    "chatId" text,
    "messageId" text,
    data text
);
CREATE TABLE public.labels (
    id text NOT NULL,
    data text
);
CREATE TABLE public.lid_map (
    id text NOT NULL,
    pn text,
    data text
);
CREATE TABLE public.messages (
    jid text,
    id text,
    "messageTimestamp" integer,
    data text
);
INSERT INTO public.auth VALUES ('app-state-sync-key-AAAAAEob', '{"id":"app-state-sync-key-AAAAAEob","data":{"keyData":"nyUOLHbDE1cYueHa8CXID0JowKf/QSUGSmus5j+xHUA=","fingerprint":{"rawId":1234567,"currentIndex":1,"deviceIndexes":[0,1]},"timestamp":"1798000000000"}}');
INSERT INTO public.auth VALUES ('app-state-sync-key-AAD//0oc', '{"id":"app-state-sync-key-AAD//0oc","data":{"keyData":"l6pH4ILo1JkxYveC1f37Psrs1E1Yaji4mIrh+DcaTvE=","fingerprint":{"rawId":1234567,"currentIndex":1,"deviceIndexes":[0,1]},"timestamp":"1798000000000"}}');
INSERT INTO public.auth VALUES ('app-state-sync-version-regular_high', '{"id":"app-state-sync-version-regular_high","data":{"version":1,"hash":{"type":"Buffer","data":"xftMkXOq7SJmf03O5zuELOlRF9HcE3c0sGrPkLkJWoKIS2D6IqWm1LfAXgWSNmLPKZQDQ6gegNZmPyXDNhWFffZx1xkbAij6fWzly4NZl6kgj5KvAWCrIIqSf+YBUyXu8zhsD5FG0mIiiNsjug+MCEkiwCcYJpzKR/BhPX2P6kE="},"indexValueMap":{"XaffeV229T1x2Hvu/DM4xLtGmFvIqmwgF7d9jMbg1Nc=":{"valueMac":{"type":"Buffer","data":"JlOu9CNt5CBOHNFu3Whu+7yIY+m4GeLq79E0sLx154s="}}}}}');
INSERT INTO public.auth VALUES ('app-state-sync-version-regular_low', '{"id":"app-state-sync-version-regular_low","data":{"version":1,"hash":{"type":"Buffer","data":"vCCbdumQJJDQcTGkQSE0SZVeYvfhJW42VJ3FtNG5rBOxqFveHdNDkXwGy+7KY6ysBiihU8Fyh8JxABRr1Dsvzsy1vBXF/GrUVYcN9kK4FAmN39hkJ4HYOkbe/SqbrCnMli2TlJn4CyBUej65PYzsjbhjQAglfLYBai0Mno68leI="},"indexValueMap":{"w0z4NOWGFgKCcmvZFUHKIU80gW4+V5v1u9uaL3t+XiM=":{"valueMac":{"type":"Buffer","data":"pMkABDBKPYtxUBUusx7lBTcVrHNO/OmVk73hmHDtfO4="}}}}}');
INSERT INTO public.auth VALUES ('creds', '{"id":"creds","data":{"noiseKey":{"private":{"type":"Buffer","data":"gMDBncKbLYhW7Wdo+HQDHDo+HkS2zY5vlhlURrNT92g="},"public":{"type":"Buffer","data":"vdFBRr13GRT/BEBUkcKcjAi+t8LmlPDjSR5e9KsjHns="}},"pairingEphemeralKeyPair":{"private":{"type":"Buffer","data":"WHgoyLMBrNGKPzB188BXowXh9yqpOKVpGJN8Vj8+R2I="},"public":{"type":"Buffer","data":"Sl/teY5dcXY/w/hMDoQIwoxdKTFp1xU7qLO0ZHnil3U="}},"signedIdentityKey":{"private":{"type":"Buffer","data":"iI22lIJDTqHBbrilJreshvJ/ruvay8kjrQ8u7N2TDVo="},"public":{"type":"Buffer","data":"ND7jjcLjKf2sdkljXlSbJmlcYvPRDgYHpktNOCwCFE0="}},"signedPreKey":{"keyPair":{"private":{"type":"Buffer","data":"yC9pjPdABw/HfaMktx6ISIRV4fi8Smbs8MCTqnE7TWk="},"public":{"type":"Buffer","data":"4YuNlzJDCKDgNG7A9EGB7n5Uy55h7zAnOi/fM6b29ws="}},"signature":{"type":"Buffer","data":"0W2fsDgXi+eZ10Jlsp59elywc0c5SvYgMq++8ngmCzefxvkaIvKwFVepxA+9vv+Upn2nlXp4gXKWe3tyqDDYDQ=="},"keyId":1},"registrationId":27,"advSecretKey":"YV2ZhlvJHqsWe6yNSXDZWdAE9AvfDvfPXdA80X/uIe8=","processedHistoryMessages":[],"nextPreKeyId":8,"firstUnuploadedPreKeyId":8,"accountSyncCounter":0,"accountSettings":{"unarchiveChats":false},"registered":true,"account":{"details":"CIetSxCAm63ZBhgHIAAoAA==","accountSignatureKey":"boOxQjQ33rY9hjQei1ju3ePNrjg/IjLOJlc6G/YA2Ts=","accountSignature":"q5+HTlbpiRKA/98D9xGSssy/HdbaQnJKK8Not5FMd1q0jezK8BJXnKQboL2fqWd44YuNaF6Q+2xPYGFmU/oViQ==","deviceSignature":"BCEByW5xYk8qBxemYkLCSTK7tqyTHPkH+/UzGNEt8zCuarJ4EiCn2XKIj7AvRmWoTRpfg3DVxUVpyvZYRjDJAQ=="},"me":{"id":"447700900001:7@s.whatsapp.net","name":"Harbour Kitchen","lid":"100000000000001:7@lid"},"signalIdentities":[{"identifier":{"name":"100000000000001:7@lid","deviceId":0},"identifierKey":{"type":"Buffer","data":"BW6DsUI0N962PYY0HotY7t3jza44PyIyziZXOhv2ANk7"}}],"platform":"android","myAppStateKeyId":"AAD//0oc"}}');
INSERT INTO public.auth VALUES ('device-list-447700900001', '{"id":"device-list-447700900001","data":["0","7"]}');
INSERT INTO public.auth VALUES ('device-list-447700900004', '{"id":"device-list-447700900004","data":["0","12"]}');
INSERT INTO public.auth VALUES ('lid-mapping-100000000000001_reverse', '{"id":"lid-mapping-100000000000001_reverse","data":"447700900001"}');
INSERT INTO public.auth VALUES ('lid-mapping-100000000000003_reverse', '{"id":"lid-mapping-100000000000003_reverse","data":"447700900003"}');
INSERT INTO public.auth VALUES ('lid-mapping-447700900001', '{"id":"lid-mapping-447700900001","data":"100000000000001"}');
INSERT INTO public.auth VALUES ('lid-mapping-447700900003', '{"id":"lid-mapping-447700900003","data":"100000000000003"}');
INSERT INTO public.auth VALUES ('pre-key-3', '{"id":"pre-key-3","data":{"private":{"type":"Buffer","data":"YNvAi4AwhAjL3HjBnaTt0/zHLGS5vCFyQb5ORiGJGUI="},"public":{"type":"Buffer","data":"TZgtYuCENnjXG7lbjlPkM8LWf2xRGy2iUFC1ucx0HGM="}}}');
INSERT INTO public.auth VALUES ('pre-key-4', '{"id":"pre-key-4","data":{"private":{"type":"Buffer","data":"aIUUkIOpkPA3rx3Y6HZeK8ina67UjQ/Sc8gQ+d/qkEA="},"public":{"type":"Buffer","data":"miWxJB9iQTrayKlgyVE+gPy3Xogc6rPzLtgDTo5Hmno="}}}');
INSERT INTO public.auth VALUES ('pre-key-5', '{"id":"pre-key-5","data":{"private":{"type":"Buffer","data":"+NV3GsMo6f9Szom5aSpgN4MvzALAv/HZvS9TfTvy0Xg="},"public":{"type":"Buffer","data":"o94d/06gbGnMKOrLhLdRihccBgW7941WK49pzFCM90s="}}}');
INSERT INTO public.auth VALUES ('pre-key-6', '{"id":"pre-key-6","data":{"private":{"type":"Buffer","data":"QJXk3eZnClG9oWUh+bKbnrDv0GD7WeHGiwFUZ9TIJX4="},"public":{"type":"Buffer","data":"XkSy6ohClYGHnfCFx8XPHujTCG9U3Pa3fIwbFj7W+Hg="}}}');
INSERT INTO public.auth VALUES ('pre-key-7', '{"id":"pre-key-7","data":{"private":{"type":"Buffer","data":"uNYsceYUnoqHuSYHjiAD5Rt4a8NEsxXojb2Nzz5cFHo="},"public":{"type":"Buffer","data":"r6EtcIaU9C6MNbepAhjDXkgapbFTAVX4bWxm7i+TW2A="}}}');
INSERT INTO public.auth VALUES ('sender-key-120363000000000001@g.us--447700900001--7', '{"id":"sender-key-120363000000000001@g.us--447700900001--7","data":{"type":"Buffer","data":"W3sic2VuZGVyS2V5SWQiOjgwMjQ4MTgwMCwic2VuZGVyQ2hhaW5LZXkiOnsiaXRlcmF0aW9uIjoxLCJzZWVkIjp7InR5cGUiOiJCdWZmZXIiLCJkYXRhIjpbODIsMjUwLDEwNSwxMjQsMjAsMTE3LDEzNywxNTQsMTAxLDExMSwxMTQsMzIsNTUsMjE1LDgwLDc4LDEwNyw1MSw5OSw4MywxMTgsMTUzLDE4MSw0LDg1LDIxNSwyMDEsMjI1LDI1MSwyMTAsMTMsMjA3XX19LCJzZW5kZXJTaWduaW5nS2V5Ijp7InB1YmxpYyI6eyJ0eXBlIjoiQnVmZmVyIiwiZGF0YSI6WzUsMjMxLDIzOSw1MiwzMyw1NSwyNTIsMTcwLDExNCw4LDE5MSw3MSwyMjgsMTEzLDE3MSwxNywxODgsOCwxNzksMjE1LDEwNCwyMjAsMjIwLDc4LDY3LDEyLDE2OSw0MCw4NSwxOTMsMjksMTQ2LDgzXX0sInByaXZhdGUiOnsidHlwZSI6IkJ1ZmZlciIsImRhdGEiOls4OCwxMDAsMjQ5LDQ1LDIyMywyNTEsMTYzLDIzLDQ1LDE4Myw1MSwzMiwyMjcsMTkyLDIwNiwxNTIsMTgzLDE4MSwxODIsMjI0LDI0OSw4LDIzNCwyMzQsMjE4LDE5NiwxMTcsMTU1LDMzLDE5LDI1MSw5OF19fSwic2VuZGVyTWVzc2FnZUtleXMiOltdfV0="}}');
INSERT INTO public.auth VALUES ('sender-key-120363000000000001@g.us--447700900002--0', '{"id":"sender-key-120363000000000001@g.us--447700900002--0","data":{"type":"Buffer","data":"W3sic2VuZGVyS2V5SWQiOjkzNDQ0MDA3OCwic2VuZGVyQ2hhaW5LZXkiOnsiaXRlcmF0aW9uIjo1LCJzZWVkIjp7InR5cGUiOiJCdWZmZXIiLCJkYXRhIjpbNTYsMzQsMTc0LDYxLDIwOCw2Myw1OSwyMzcsMTgxLDMwLDQ5LDk2LDExLDIwOSwxNjAsMjMzLDE2LDM4LDE4MCwyMTQsMTIsMSwxNTAsMTcsMzgsMTkyLDY0LDI2LDEyNCwyMjAsMjExLDI4XX19LCJzZW5kZXJTaWduaW5nS2V5Ijp7InB1YmxpYyI6eyJ0eXBlIjoiQnVmZmVyIiwiZGF0YSI6WzUsNzUsMjQwLDE2NCw5LDIwNCwxMDUsNDMsMjksMjM5LDE3MiwyMjYsNzAsMTE1LDg0LDEzMiw2MiwyMDcsMTMsMzgsMTExLDE4NywxNDQsMTkyLDYsMTMwLDE2OCwxMjIsMTI5LDIzNiwxNzYsMTUxLDY3XX0sInByaXZhdGUiOnsidHlwZSI6IkJ1ZmZlciIsImRhdGEiOltdfX0sInNlbmRlck1lc3NhZ2VLZXlzIjpbeyJpdGVyYXRpb24iOjEsInNlZWQiOnsidHlwZSI6IkJ1ZmZlciIsImRhdGEiOlsyMzksMjAzLDEsMTA4LDE1MywxOTgsMTkxLDUsMTI2LDE3OCwxMzIsMTQsMjA5LDcsMTE2LDIzOSwxMjAsMTQ3LDk4LDkyLDUyLDE5MSw5OSwxODQsMTI3LDIwOCw4MCw0Myw1NiwyMjIsODcsOTldfX0seyJpdGVyYXRpb24iOjIsInNlZWQiOnsidHlwZSI6IkJ1ZmZlciIsImRhdGEiOlsxMjcsMjM0LDE2MiwyOCwxNTEsMjUzLDQ2LDEwMywxODUsMTcwLDIwOSwyMTYsMTMzLDE5NiwyMzEsMTY5LDIwOSwyNTEsNTEsMTg0LDc5LDE0MCwyMTEsOTYsMTMxLDE5MSwyNDYsNDcsMTAyLDIzOCwxMzQsMjMwXX19LHsiaXRlcmF0aW9uIjozLCJzZWVkIjp7InR5cGUiOiJCdWZmZXIiLCJkYXRhIjpbMTYxLDE0OCwxNTgsMzYsMjUyLDIyNiw1OCw0OSw4OCw0OSwxNjQsMCwyMjIsMTIxLDI0LDEzNSwxOTYsMjI3LDIsMjM2LDEyMywyNTAsMTAxLDU1LDIzOSwyMTksMjUsMiw0NCwxNjIsMTYzLDEwNF19fV19XQ=="}}');
INSERT INTO public.auth VALUES ('sender-key-memory-120363000000000001@g.us', '{"id":"sender-key-memory-120363000000000001@g.us","data":{"447700900002@s.whatsapp.net":true}}');
INSERT INTO public.auth VALUES ('session-100000000000003_1.0', '{"id":"session-100000000000003_1.0","data":{"_sessions":{"BR9ZHIoQ+W8eLhgFwc46yI0aAGr4b8qYRo02P938xDMt":{"registrationId":136,"currentRatchet":{"ephemeralKeyPair":{"pubKey":"BaNLXSkbTS49pKUD1Q4e+UqMwtH3GTO+bF9mfz6CJKU7","privKey":"MLuZv0W29R1EY9fz9nrJmOr7jDXtr1vRCMtZrwNw50w="},"lastRemoteEphemeralKey":"BbH83Jy/aXU4eIOrT5ksyuhzeTxCi6/FQK4biqKJtrNQ","previousCounter":0,"rootKey":"mNcjwRt9NA38i0DEIUv/yVaLEo5xJyq94nyCCMbYvZo="},"indexInfo":{"baseKey":"BR9ZHIoQ+W8eLhgFwc46yI0aAGr4b8qYRo02P938xDMt","baseKeyType":1,"closed":-1,"used":1798429174438,"created":1798429174438,"remoteIdentityKey":"BTZgLXRaUQAc4k2iDqkKwFiPG5LqSFIE3qmQPz7E9mJi"},"_chains":{"BaNLXSkbTS49pKUD1Q4e+UqMwtH3GTO+bF9mfz6CJKU7":{"chainKey":{"counter":0,"key":"TRxAQ+ci0K/Pae7nStgAbZIevCVxZGjjgNZGDlSzONQ="},"chainType":1,"messageKeys":{}}},"pendingPreKey":{"signedKeyId":1,"baseKey":"BR9ZHIoQ+W8eLhgFwc46yI0aAGr4b8qYRo02P938xDMt","preKeyId":1}}},"version":"v1"}}');
INSERT INTO public.auth VALUES ('session-447700900002.0', '{"id":"session-447700900002.0","data":{"_sessions":{"BTdZKGVNqoO80GO816UtYFUb3iDTYTtr8NihLrChxbcp":{"registrationId":40,"currentRatchet":{"ephemeralKeyPair":{"pubKey":"BTLmnIGc+QvA7kBFytGVPtw7kEMIGBEwZOTjLCtK0XB8","privKey":"4DuUSb1/vjuYwpUzJvi6Xbyf6uJzLWREe2JxrLpUUlE="},"lastRemoteEphemeralKey":"BQ2VtC+OaibKCOkhl4jSYAscDrVwgPhCra5vgxP8WZgk","previousCounter":0,"rootKey":"P+6w05JoEd6C1mB/YCJl+XVXEoKcjA+T+EWaZbTJHpc="},"indexInfo":{"baseKey":"BTdZKGVNqoO80GO816UtYFUb3iDTYTtr8NihLrChxbcp","baseKeyType":2,"closed":-1,"used":1798429174385,"created":1798429174339,"remoteIdentityKey":"BRG28ojCJw0W940W0gp1puJ3sa+4NWEJOxvtpVo62DtP"},"_chains":{"BdqFCxYPA2V9hBTBWCD3VPnFMcZxM5SFO7YaAyjgZ+UN":{"chainKey":{"counter":0},"chainType":2,"messageKeys":{}},"BY50fFPO8cspXHknt0W9raO15nNOFnYKKoxVNLzZc15O":{"chainKey":{"counter":0},"chainType":2,"messageKeys":{}},"BXIUTLiymBMl0C6XT/LANrMFlkZfEC1kTGV1Gi6CEHYv":{"chainKey":{"counter":0},"chainType":2,"messageKeys":{}},"BQ2VtC+OaibKCOkhl4jSYAscDrVwgPhCra5vgxP8WZgk":{"chainKey":{"counter":0,"key":"YZuSy34kf9YUDEAaH32tYGRTMxLSmsYTFvOl4rKhiSY="},"chainType":2,"messageKeys":{}},"BTLmnIGc+QvA7kBFytGVPtw7kEMIGBEwZOTjLCtK0XB8":{"chainKey":{"counter":-1,"key":"p0NhWk4DIboCMup8qu9MH/6SOE4fwGvJk837TPKSIaM="},"chainType":1,"messageKeys":{}}}}},"version":"v1"}}');
INSERT INTO public.auth VALUES ('session-447700900004.12', '{"id":"session-447700900004.12","data":{"_sessions":{"BQI7vMrGzvqE2u9A6CNOrLBr1FbsvaNPnIae+NYXGRtR":{"registrationId":199,"currentRatchet":{"ephemeralKeyPair":{"pubKey":"BZzPRPhCAz20WomOCsRdeEmyhI84Slh7MyXjXx76/ctG","privKey":"QFddKYuQOfP1oMb4uVEMqEHVFcmhfHmYpDSNN4u5CU0="},"lastRemoteEphemeralKey":"BTMH6icK/S0+EN2iPxhnXaIeHCZ04Dw4RBah/HnNxO5y","previousCounter":0,"rootKey":"H8Nn8fRBovu7zaDJkKGakpvwbR0sJ1dkifCE7TPdISE="},"indexInfo":{"baseKey":"BQI7vMrGzvqE2u9A6CNOrLBr1FbsvaNPnIae+NYXGRtR","baseKeyType":2,"closed":-1,"used":1798429174429,"created":1798429174395,"remoteIdentityKey":"BZ0lldOHUoSUU/5fnKgOmDZu+pLybZNABuGyNfQlqT1o"},"_chains":{"BY2kWa4Hi29Gjt1X2to6pZNHwETzqv8Ec4Wv/QdXfUVt":{"chainKey":{"counter":0},"chainType":2,"messageKeys":{}},"BT4wVGxiIrq4ZYLmQvVHzYcQKkOQCb7iZC4iCsdhD5Ah":{"chainKey":{"counter":2},"chainType":2,"messageKeys":{"1":"vGOyNuk3qPLEAhM16doHOqAYS9NyWxQP7vwQlQ0g+JI="}},"BTMH6icK/S0+EN2iPxhnXaIeHCZ04Dw4RBah/HnNxO5y":{"chainKey":{"counter":2,"key":"C128G3dMBJOGytp0hHyfuo9dcnuH1hkbd34uiOuff34="},"chainType":2,"messageKeys":{"1":"0muA54NQsjTqwSgo7jjbm+Uj67ExAD+gVnXarnsSB6w="}},"BZzPRPhCAz20WomOCsRdeEmyhI84Slh7MyXjXx76/ctG":{"chainKey":{"counter":-1,"key":"93SE5eP0gHohqDEmJLUKuAkKIVqRZwD+me9FkUNBLLQ="},"chainType":1,"messageKeys":{}}}}},"version":"v1"}}');
INSERT INTO public.auth VALUES ('tctoken-447700900002@s.whatsapp.net', '{"id":"tctoken-447700900002@s.whatsapp.net","data":{"token":{"type":"Buffer","data":"GmUPbQH+QqY2QrfxiHjYzB8bS4DKyZdg"},"timestamp":"1798000000"}}');
INSERT INTO public.chats VALUES ('447700900003@s.whatsapp.net', 1798430400, '{"id":"447700900003@s.whatsapp.net","unreadCount":3,"conversationTimestamp":1798430400}');
INSERT INTO public.contacts VALUES ('447700900003@s.whatsapp.net', '{"id":"447700900003@s.whatsapp.net","name":"Ana","notify":"ana"}');
