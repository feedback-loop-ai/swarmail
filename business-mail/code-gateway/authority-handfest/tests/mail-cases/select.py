#!/usr/bin/env python3
"""Selects the steps of Handfest's mail cases that concern codes, for a gateway without folders.

Usage: select.py HANDFEST_CHECKOUT, from this directory. It writes cases.json and left-out.md.

A folder becomes a mailbox, a message ID a UUID, and a code digits of the same number. Nothing is
changed in what a case expects: who gets an answer, which one, and each record.
"""

import hashlib
import json
import pathlib
import re
import sys

SUITE = "crates/handfest-pep/examples/mail_conformance/suite"
MAILBOXES = {"pilot@example.org": "alpha", "second@example.net": "bravo"}
SESSIONS = {
    "all", "bravo", "code", "code-30-seconds", "code-1-call", "code-2-calls", "narrow", "unowned-root",
    "other-owner", "other-actor", "changed-signature", "changed-root-signature", "no-grant",
}
GROUPS = [
    (r"id\.", "It is about the forms and aliases of mail addresses, or about tenants. The gateway takes a "
     "name of Swarmail and serves one tenant. `a_grant_reaches_no_mailbox_with_a_similar_name` and "
     "`a_request_without_an_accepted_form_is_judged_by_nobody` stand in."),
    (r"wire\.", "It is about the message format of Handfest's example server. The gateway has its own: "
     "`a_request_without_an_accepted_form_is_judged_by_nobody` stands in."),
    (r"code\.(form|bounds|kinds)", "It is about codes with letters. Swarmail finds digits alone: "
     "`every_reason_gives_the_one_refusal_and_a_record` stands in."),
    (r"fact\.|paired\.", "It is about conditions on facts of the message, such as its sender. The "
     "gateway's definition has no facts, so no grant can state one."),
]


def number(text, length):
    return str(int(hashlib.sha256(text.encode()).hexdigest(), 16))[-length:]


def message_id(text):
    name = hashlib.sha256(text.encode()).hexdigest()
    return "-".join([name[:8], name[8:12], name[12:16], name[16:20], name[20:32]])


def code(text):
    return None if text is None else number(text, len(text))


def mailbox(name, folder):
    name = name.removeprefix("m-")
    return name if folder == "inbox" else f"{name}.{folder}"


def message(stored, name):
    return {"mailbox": mailbox(name, stored["folder"]), "message": message_id(stored["id"]),
            "code": code(stored.get("code"))}


class LeftOut(Exception):
    pass


def request(step):
    """The step for the gateway, or None if it asks for something that is no code."""
    asked = step["action"]["request"]
    operation = asked["operation"]
    (kind, fields), = operation.items()
    if kind not in ("read", "wait") or fields.get("part") != "code":
        return None
    if asked["session"] not in SESSIONS:
        raise LeftOut("Its grants name actions or facts that the gateway's definition does not have.")
    if fields["address"] not in MAILBOXES:
        return None  # An address that names no mailbox. The gateway gets names, which it cannot look up.
    made = {"do": kind, "name": asked["name"], "session": asked["session"],
            "mailbox": mailbox(MAILBOXES[fields["address"]], fields["folder"])}
    if kind == "read":
        made["message"] = message_id(fields["message"])
    return made


def expected(step, names):
    replies = {}
    for reply in step.get("replies", []):
        to, what = reply["to"], reply["reply"]
        if isinstance(what, dict):
            (_, value), = what.items()
            what = {"message": message_id(value["message"]), "code": code(value["value"])}
        assert to in names
        replies[to] = what
    records = []
    for record in step.get("records", []):
        assert record["action"] == "mail.code.read", record
        _, name, folder, last = record["resource"].split("/")
        last = message_id(last) if last else ""
        records.append({"code": record.get("code"), "actor": record["actor"], "charged": len(record["charged"]),
                        "resource": f"mailbox/{mailbox(name, folder)}/{last}"})
    return replies, records


def translate(case):
    if case["world"] != "first":
        raise LeftOut("It is about conditions on facts of the message. The gateway's definition has no facts.")
    steps, names = [], set()
    for step in case["steps"]:
        action = step["action"]
        kind = action if isinstance(action, str) else next(iter(action))
        if kind == "request":
            made = request(step)
            if made is None:
                if next(iter(action["request"]["operation"])) in ("subscribe", "wait") and not step.get("replies"):
                    # The steps before it stand for themselves.
                    if any(step["replies"] or step["records"] for step in steps):
                        break
                    raise LeftOut("It needs a stream of messages. The gateway has reads and waits alone.")
                continue
            names.add(made["name"])
        elif kind == "tick":
            made = {"do": "tick"}
        elif kind == "advance":
            wall, nanos = action["advance"]["wall_seconds"], action["advance"]["monotonic_nanos"]
            if wall < 0 or nanos != wall * 10**9:
                raise LeftOut("Its clocks do not agree. The gateway's limits on that are Handfest's own.")
            made = {"do": "advance", "seconds": wall}
        elif kind == "arrive":
            arrived = action["arrive"]
            stored = dict(arrived["message"], folder=arrived["folder"])
            made = {"do": "arrive"} | message(stored, arrived["mailbox"])
        elif kind == "revoke":
            if "list" in action["revoke"]:
                continue  # A grant that no selected session uses.
            made = {"do": "revoke", "revocation": action["revoke"]}
        else:
            raise LeftOut("It is about faults of facts. The gateway's definition has no facts.")
        if "during" in step:
            during = step["during"]
            if during["point"] != "observation":
                raise LeftOut("It moves the clock inside a commit of Handfest, where the gateway has no part.")
            made["during"] = (
                {"revoke": during["revoke"]} if "revoke" in during else {"seconds": during["advance"]["wall_seconds"]}
            )
        if step.get("ledger_fault"):
            made["ledger_fault"] = True
        made["replies"], made["records"] = expected(step, names)
        steps.append(made)
    if not names:
        raise LeftOut("No step asks for one code of a mailbox: it lists, searches, follows a stream, reads other "
                      "parts or names no mailbox.")
    return {"id": case["id"], "steps": steps}


def reason_for(case):
    for pattern, reason in GROUPS:
        if re.match(pattern, case["id"]):
            raise LeftOut(reason)
    return translate(case)


def main():
    suite = pathlib.Path(sys.argv[1]) / SUITE
    cases = json.loads((suite / "cases.json").read_text())["cases"]
    world = json.loads((suite / "mailboxes.json").read_text())["worlds"]["first"]
    selected, left_out = [], {}
    for case in cases:
        try:
            selected.append(reason_for(case))
        except LeftOut as reason:
            left_out.setdefault(str(reason), []).append(case["id"])
    stored = [message(one, name) for name, messages in world.items() for one in messages]
    result = {"stored": stored, "cases": selected}
    pathlib.Path("cases.json").write_text(json.dumps(result, indent=1) + "\n")
    lines = ["# Handfest's mail cases that the gateway does not run", "",
             f"Written by `select.py`. {len(selected)} of the {len(cases)} cases run, with the steps that ask for a "
             "code, up to the first that opens a stream of messages. The others are left out for these reasons.", ""]
    for reason, names in left_out.items():
        lines += [f"- {reason}", "  " + ", ".join(f"`{name}`" for name in names) + ".", ""]
    pathlib.Path("left-out.md").write_text("\n".join(lines).rstrip() + "\n")


main()
