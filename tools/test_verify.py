"""Fast host-only regression tests for the release and transcript gates."""
import datetime
import os
import pathlib
import tempfile
import types
import unittest
from unittest.mock import patch
import verify

class VerifyTests(unittest.TestCase):
    def test_provenance_and_hash(self):
        name = next(iter(verify.TARGETS))
        rec = dict(schema=2, hash=verify.crate_hash(name), result=verify.TARGETS[name][1],
                   compiler=verify.COMPILER_SHA, upstream=(verify.ROOT / "RATTLE_COMMIT").read_text().strip(),
                   commit="a"*40, log_sha256="b"*64, run="42", attempt="1",
                   date=datetime.date.today().isoformat())
        self.assertTrue(verify.record_valid(name, rec))
        for k, v in {"compiler":"bogus","run":"bogus","date":"1900-01-01","hash":"wrong"}.items():
            self.assertFalse(verify.record_valid(name, dict(rec, **{k:v})))
        with patch.dict(os.environ, {"GITHUB_RUN_ID":"43", "GITHUB_RUN_ATTEMPT":"1", "GITHUB_SHA":"a"*40}):
            self.assertFalse(verify.record_valid(name, rec, exact=True))

    def test_answers_reject_wrong_status_and_stderr(self):
        name = next(k for k,v in verify.TARGETS.items() if v[1]=="answers")
        def run(*a, **kw):
            script=pathlib.Path(kw["stdin"].name)
            return types.SimpleNamespace(stdout=script.with_suffix(".out").read_text(), returncode=99, stderr="")
        with patch.object(verify, "bazel", return_value=(0,"mock")), patch.object(verify.subprocess,"run",side_effect=run):
            self.assertFalse(verify.run(name)[0])

    def test_empty_fixtures(self):
        name = next(k for k,v in verify.TARGETS.items() if v[1]=="answers")
        with tempfile.TemporaryDirectory() as d, patch.object(verify, "TRANSCRIPTS", pathlib.Path(d)), patch.object(verify,"bazel",return_value=(0,"mock")):
            self.assertFalse(verify.run(name)[0])

    def test_all_fixtures_match_mocked_process(self):
        name = next(k for k,v in verify.TARGETS.items() if v[1]=="answers")
        def run(*a, **kw):
            if "stdin" not in kw:
                self.assertIn("lifecycle_v02.py", str(a[0]))
                return types.SimpleNamespace(stdout="model matched", returncode=0, stderr="")
            script=pathlib.Path(kw["stdin"].name)
            return types.SimpleNamespace(stdout=script.with_suffix(".out").read_text(), returncode=int(script.with_suffix(".status").read_text()), stderr="")
        with patch.object(verify,"bazel",return_value=(0,"mock")), patch.object(verify.subprocess,"run",side_effect=run):
            self.assertTrue(verify.run(name)[0])

if __name__ == "__main__":
    unittest.main()
