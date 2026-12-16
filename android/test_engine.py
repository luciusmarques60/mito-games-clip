import sys, unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent/'app/src/main/python'))
from engine import options
class Callback:
    def __init__(self):self.cancel=False;self.events=[]
    def cancelled(self):return self.cancel
    def progress(self,v,s):self.events.append((v,s))
class Tests(unittest.TestCase):
    def test_video(self):
        for h in (0,1080,720,480,360):
            o=options('https://example.com/v','/tmp/test',False,h,Callback())
            self.assertNotIn('+',o['format']);self.assertTrue(o['noplaylist']);self.assertFalse(o['allow_unplayable_formats'])
            if h:self.assertIn(f'[height<={h}]',o['format'])
    def test_audio(self):self.assertIn('bestaudio',options('https://example.com/a','/tmp',True,0,Callback())['format'])
    def test_bad_urls(self):
        for u in ('file:///tmp/a','ftp://example.org/v','https://u:p@example.org/a','https:///'):
            with self.assertRaises(ValueError):options(u,'/tmp',False,0,Callback())
    def test_bad_quality(self):
        with self.assertRaises(ValueError):options('https://example.com/a','/tmp',False,999,Callback())
    def test_progress_cancel(self):
        c=Callback();hook=options('https://example.com/a','/tmp',False,0,c)['progress_hooks'][0];hook({'downloaded_bytes':5,'total_bytes':10,'status':'downloading'});self.assertEqual(c.events,[(.5,'downloading')]);c.cancel=True
        with self.assertRaises(RuntimeError):hook({})
if __name__=='__main__':unittest.main(verbosity=2)
