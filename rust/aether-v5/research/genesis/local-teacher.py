"""Gather bounded English paraphrases from one local open-weight teacher."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

model_path, out = map(Path, sys.argv[1:3])
runner = Path(sys.argv[3])

tasks = [
    ("shelf", "oak", "maple"), ("notebook", "lined", "plain"), ("finish", "matte", "glossy"),
    ("route", "coastal", "inland"), ("envelope", "cream", "white"), ("tray", "round", "square"),
    ("curtain", "linen", "cotton"), ("charger", "corded", "wireless"), ("venue", "auditorium", "studio"),
    ("marker", "purple", "orange"), ("bag", "canvas", "nylon"), ("speaker", "portable", "stationary"),
    ("dressing", "lemon", "vinegar"), ("seating", "rows", "circles"), ("frame", "black", "silver"),
    ("cup", "paper", "ceramic"), ("label", "small", "large"), ("gloves", "wool", "silk"),
]
accepted, audit = [], []
for topic, old, new in tasks:
    for variant in range(2):
        question = (f"We reconsidered the {topic}. Which type was finally confirmed?" if variant == 0
                    else f"I remember {old}. What does the latest {topic} note say?")
        context = f"Previous choice for {topic}: {old}."
        evidence = f"The confirmed choice for {topic} is {new}."
        prompt = (
            "<|im_start|>system\nWrite one short natural English customer-support sentence. "
            "Use only the current confirmed fact. Do not add explanations or figures.<|im_end|>\n"
            f"<|im_start|>user\nOld note: {context}\nCurrent verified note: {evidence}\nQuestion: {question}<|im_end|>\n"
            "<|im_start|>assistant\n"
        )
        response = subprocess.run([str(runner), "-m", str(model_path), "-c", "512", "-t", "4",
                                   "-ngl", "0", "-n", "36", "-s", str(5620 + variant), "--temp", "0.3",
                                   "--no-display-prompt", "-no-cnv", "-p", prompt],
                                  capture_output=True, encoding="utf8", errors="replace", timeout=45,
                                  creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        if response.returncode:
            raise RuntimeError(response.stderr[-1200:])
        raw = response.stdout.split("<|im_end|>", 1)[0].strip()
        text = raw.removesuffix("[end of text]").strip()
        # Scope the teacher labels to a single affirmative selection.
        good = (len(text) <= 100 and bool(re.fullmatch(r"""[\w ,.'"\-]+""", text)) and not re.search(r"\d|\b(?:no|not|never|unknown|but|both|either|or|would|may|might|should)\b", text, re.I)
                and bool(re.search(rf"\b{new}\b", text, re.I)) and not re.search(rf"\b{old}\b", text, re.I)
                and bool(re.search(rf"\b{topic}\b", text, re.I)) and text.count(".") <= 1)
        audit.append({"topic": topic, "variant": variant, "accepted": good, "target": text, "raw": raw})
        if good:
            accepted.append({"prompt": f"C:{context}\nE:{evidence}\nU:{question}\nA:",
                             "target": text, "family": "v56-teacher-" + topic,
                             "source": "local-smollm2"})
            print(f"accepted {topic}/{variant}", flush=True)
manifest = {
    "teacher": "SmolLM2-135M-Instruct Q3_K_M", "license": "Apache-2.0 base model",
    "sha256": hashlib.sha256(model_path.read_bytes()).hexdigest(),
    "rows": accepted, "audit": audit,
}
out.write_text(json.dumps(manifest, ensure_ascii=False, indent=2), encoding="utf8")
print(f"accepted {len(accepted)} of {len(audit)}", flush=True)
