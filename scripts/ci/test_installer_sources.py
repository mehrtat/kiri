#!/usr/bin/env python3
"""The files the Windows installer's source names from the repository exist.

A renamed brand file broke the 0.6.0 MSI build (WIX0103) after every other
check had passed; this catches it with the script tests.

    python3 -m unittest discover -s scripts/ci -p 'test_installer_sources.py'
"""
import os
import re
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WXS = os.path.join(ROOT, "installer", "windows", "kiri.wxs")


class InstallerSources(unittest.TestCase):
    def test_every_repository_file_the_wxs_names_exists(self):
        text = open(WXS, encoding="utf-8").read()
        names = re.findall(r'(?:SourceFile|Source)="(\.\.\\\.\.\\[^"]+)"', text)
        self.assertTrue(names, "no repository file found in kiri.wxs")
        for name in names:
            path = os.path.normpath(os.path.join(os.path.dirname(WXS), name.replace("\\", "/")))
            self.assertTrue(os.path.isfile(path), f"kiri.wxs names {name}, which is not in the repository")


if __name__ == "__main__":
    unittest.main()
