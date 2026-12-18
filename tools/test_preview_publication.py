import copy
import importlib.util
import os
from pathlib import Path
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("preview", Path(__file__).with_name("preview-publication.py"))
preview = importlib.util.module_from_spec(spec)
spec.loader.exec_module(preview)

class ProvenanceTests(unittest.TestCase):
    def setUp(self):
        self.sha = "a" * 40
        self.run = dict(head_sha=self.sha, head_branch="main", path=".github/workflows/build.yml",
                        event="workflow_dispatch", status="completed", conclusion="success",
                        repository=dict(full_name=preview.REPO), run_attempt=2)
        self.jobs = [dict(name=n, conclusion="success") for n in
                     ["verify", "verify-release-set", "artwork-reproducibility",
                      *[f"package ({i})" for i in range(5)], "arch-desktop-acceptance / arch-desktop-acceptance"]]
        self.artifact = dict(id=9, name="verified-release-set", expired=False,
                             workflow_run=dict(id=7, head_sha=self.sha), digest="sha256:" + "b" * 64)

    def api(self, path):
        if path == "git/ref/heads/main": return dict(object=dict(sha=self.sha))
        if path == "actions/runs/7": return self.run
        if path == "actions/runs/7/attempts/2/jobs?per_page=100": return dict(jobs=self.jobs)
        if path == "actions/runs/7/artifacts?per_page=100": return dict(artifacts=[self.artifact])
        raise AssertionError(path)

    def verify(self):
        with patch.dict(os.environ, CANDIDATE_RUN="7"), patch.object(preview, "api", self.api):
            preview.check_provenance()

    def test_accepts_exact_successful_run_and_attempt(self):
        self.verify()
        self.assertEqual(preview.BUILD, "github-7-2")
        self.assertEqual(preview.ARTIFACT, 9)

    def test_rejects_wrong_commit_workflow_branch_event_or_result(self):
        for key, value in [("head_sha","c"*40), ("head_branch","other"), ("path","other.yml"),
                           ("event","push"), ("status","in_progress"), ("conclusion","failure")]:
            with self.subTest(key=key):
                old=self.run[key]; self.run[key]=value
                with self.assertRaises(RuntimeError): self.verify()
                self.run[key]=old

    def test_requires_all_jobs(self):
        for job in self.jobs:
            old=job["conclusion"];job["conclusion"]="failure"
            with self.assertRaises(RuntimeError): self.verify()
            job["conclusion"]=old

    def test_rejects_expired_or_foreign_artifact(self):
        self.artifact["expired"]=True
        with self.assertRaises(RuntimeError): self.verify()
        self.artifact["expired"]=False
        self.artifact["workflow_run"]["id"]=8
        with self.assertRaises(RuntimeError): self.verify()

    def test_refuses_implicit_candidate_run(self):
        with patch.dict(os.environ, CANDIDATE_RUN=""):
            with self.assertRaises(RuntimeError): preview.check_provenance()

if __name__ == "__main__":
    unittest.main()
