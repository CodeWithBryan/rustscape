   case"openArgs":{List l=(List)a.get("args");Object[] v=new Object[l.size()];for(int i=0;i<v.length;i++)v[i]=openArg(l.get(i));return interp.open(Rec.n(a.get("key")),v);}
