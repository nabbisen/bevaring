"""A browser, driven by its debugging protocol over a pipe. Standard library only."""

from __future__ import annotations

import json
import os
import select
import shutil
import subprocess
import time
from pathlib import Path


class Browser:
    def __init__(self, program: Path, profile: Path, environment: dict[str, str], log: Path, *extra: str) -> None:
        self.profile = profile
        command_read, self.command_write = os.pipe()
        self.answer_read, answer_write = os.pipe()

        def wire() -> None:
            # The browser reads commands on 3 and answers on 4.
            a = os.dup(command_read)
            b = os.dup(answer_write)
            os.dup2(a, 3)
            os.dup2(b, 4)

        self.log = open(log, "wb")
        self.process = subprocess.Popen(
            [
                str(program),
                "--remote-debugging-pipe",
                f"--user-data-dir={profile}",
                "--no-first-run",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-sync",
                "--hide-scrollbars",
                "--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1",
                *extra,
            ],
            preexec_fn=wire,
            close_fds=False,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=self.log,
            env=environment,
            start_new_session=True,
        )
        os.close(command_read)
        os.close(answer_write)
        self.buffer = b""
        self.number = 0
        self.events: list[dict] = []
        self.session: str | None = None
        context = self.call("Target.createBrowserContext", top=True)["browserContextId"]
        target = self.call("Target.createTarget", top=True, url="about:blank", browserContextId=context)["targetId"]
        self.session = self.call("Target.attachToTarget", top=True, targetId=target, flatten=True)["sessionId"]
        self.call("Page.enable")
        self.call("DOM.enable")
        self.call("CSS.enable")

    def _read(self, timeout: float = 30.0) -> dict:
        deadline = time.monotonic() + timeout
        while b"\0" not in self.buffer:
            ready, _, _ = select.select([self.answer_read], [], [], max(0.0, deadline - time.monotonic()))
            if not ready:
                raise RuntimeError("the browser did not answer")
            chunk = os.read(self.answer_read, 1 << 20)
            if not chunk:
                raise RuntimeError("the browser ended")
            self.buffer += chunk
        message, self.buffer = self.buffer.split(b"\0", 1)
        return json.loads(message)

    def call(self, method: str, top: bool = False, **parameters) -> dict:
        self.number += 1
        message = {"id": self.number, "method": method, "params": parameters}
        if not top and self.session:
            message["sessionId"] = self.session
        os.write(self.command_write, json.dumps(message).encode() + b"\0")
        while True:
            answer = self._read()
            if answer.get("id") == self.number:
                if "error" in answer:
                    raise RuntimeError(f"{method}: {answer['error']}")
                return answer.get("result", {})
            self.events.append(answer)

    def go(self, url: str) -> None:
        self.events.clear()
        answer = self.call("Page.navigate", url=url)
        if answer.get("errorText"):
            raise RuntimeError(answer["errorText"])
        while not any(event.get("method") == "Page.loadEventFired" for event in self.events):
            self.events.append(self._read())

    def value(self, expression: str):
        answer = self.call("Runtime.evaluate", expression=expression, returnByValue=True)
        if "exceptionDetails" in answer:
            raise RuntimeError(str(answer["exceptionDetails"])[:400])
        return answer["result"].get("value")

    def size(self, width: int, height: int = 900) -> None:
        self.call("Emulation.setDeviceMetricsOverride", width=width, height=height, deviceScaleFactor=1, mobile=False)

    def fonts_of(self, selector: str) -> list[tuple[str, int]]:
        document = self.call("DOM.getDocument")["root"]["nodeId"]
        node = self.call("DOM.querySelector", nodeId=document, selector=selector)["nodeId"]
        return sorted((font["familyName"], font["glyphCount"]) for font in self.call("CSS.getPlatformFontsForNode", nodeId=node)["fonts"])

    def family(self) -> list[int]:
        """The processes of the browser: they share its session."""
        listed = subprocess.run(["pgrep", "-s", str(self.process.pid)], capture_output=True, text=True).stdout.split()
        return [int(number) for number in listed]

    def close(self) -> None:
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait(timeout=15)
        self.log.close()
        shutil.rmtree(self.profile, ignore_errors=True)
