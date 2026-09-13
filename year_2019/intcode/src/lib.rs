use std::sync::Arc;
use tokio::task::JoinHandle;
use tokio::sync::{mpsc, Mutex, MutexGuard};
use tokio::runtime::Builder;

#[derive(Clone)]
pub struct Computer {
    memory: Arc<Mutex<Vec<i64>>>,
    input_tx: mpsc::Sender<i64>,
    input_rx: Arc<Mutex<mpsc::Receiver<i64>>>,
    output_tx: mpsc::Sender<i64>,
    output_rx: Arc<Mutex<mpsc::Receiver<i64>>>
}

#[derive(Clone)]
struct Executor {
    memory: Arc<Mutex<Vec<i64>>>,
    input_rx: Arc<Mutex<mpsc::Receiver<i64>>>,
    output_tx: mpsc::Sender<i64>
}

impl Computer {

    const OPERANDS: [usize; 10] = [0, 3, 3, 1, 1, 2, 2, 3, 3, 1];
    const OUTPUT_REG: [usize; 10] = [usize::MAX, 2, 2, 0, usize::MAX, usize::MAX, usize::MAX, 2, 2, usize::MAX];

    pub fn new() -> Computer {
        let (input_tx, input_rx) = mpsc::channel::<i64>(32);
        let (output_tx, output_rx) = mpsc::channel::<i64>(32);
        Computer { 
            memory: Arc::new(Mutex::new(Vec::new())), 
            input_tx, input_rx: (Arc::new(Mutex::new(input_rx))), 
            output_tx, output_rx : (Arc::new(Mutex::new(output_rx)))
        }
    }

    pub fn load_program(&self, code: &str) {
        *self.memory.try_lock().unwrap() = code
            .trim()
            .split(',')
            .map(|s| s.parse::<i64>().unwrap())
            .collect();
    }

    pub fn read(&self, address: usize) -> Option<i64> {
        self.memory.try_lock().unwrap().get(address).copied()
    }

    pub fn write(&self, address: usize, value: i64) -> Result<(), &'static str> {
        *self.memory.try_lock().unwrap()
            .get_mut(address)
            .ok_or("Tried to write to an out of bounds address")? = value;
        Ok(())
    }

    pub fn dump(&self) -> Vec<i64> {
        self.memory.try_lock().unwrap().clone()
    }

    pub fn input(&self, value: i64) {
        self.input_tx.try_send(value).unwrap();
    }

    pub async fn input_async(&self, value: i64) {
        self.input_tx.send(value).await.unwrap();
    }

    pub fn output(&self) -> Option<i64> {
        self.output_rx.try_lock().unwrap().try_recv().ok()
    }

    pub async fn output_async(&self) -> Option<i64> {
        self.output_rx.lock().await.recv().await
    }

    pub fn run_async(&self) -> JoinHandle<Result<(), &'static str>> {
        let cpu = Executor {
            memory: Arc::clone(&self.memory),
            input_rx: Arc::clone(&self.input_rx),
            output_tx: self.output_tx.clone()
        };
        tokio::spawn(Computer::execute(cpu))
    }

    pub fn run(&self) -> Result<(), &str> {
        let cpu = Executor {
            memory: Arc::clone(&self.memory),
            input_rx: Arc::clone(&self.input_rx),
            output_tx: self.output_tx.clone()
        };
        Builder::new_current_thread().build().unwrap().block_on(Computer::execute(cpu))
    }

    fn get_or_malloc<'a>(memory: &'a mut MutexGuard<'_, Vec<i64>>, address: i64) -> Result<&'a i64, &'static str> {
        if address < 0 {
            return Err("Tried to access a negative address")
        }
        else if address as usize >= memory.len() {
            memory.resize_with(address as usize + 1, Default::default);
        }
        Ok(memory.get(address as usize).unwrap())
    }

    fn get_mut_or_malloc<'a>(memory: &'a mut MutexGuard<'_, Vec<i64>>, address: i64) -> Result<&'a mut i64, &'static str> {
        if address < 0 {
            return Err("Tried to access a negative address")
        }
        else if address as usize >= memory.len() {
            memory.resize_with(address as usize + 1, Default::default);
        }
        Ok(memory.get_mut(address as usize).unwrap())
    }

    async fn execute(exec: Executor) -> Result<(), &'static str> {
        let mut ip: usize = 0;
        let mut rb: i64 = 0;

        loop {
            let mut memory = exec.memory.lock().await;

            let &param_opcode = memory
                .get(ip)
                .ok_or("Tried to execute an instruction from a wrong index")?;

            let opcode = (param_opcode % 100) as usize;
            let mut param_modes = param_opcode / 100;

            if opcode == 99 {
                break Ok(())
            }

            let &nb_operands = Computer::OPERANDS
                .get(opcode)
                .ok_or("Tried to execute an invalid instruction")?;

            if ip + nb_operands > memory.len() {
                memory.resize_with(ip + nb_operands + 1, Default::default);
            }

            let mut params = memory
                .get(ip+1..=(ip+nb_operands))
                .ok_or("Tried to execute an instruction with out of bounds parameters placeholders")?
                .iter()
                .map(|x| *x)
                .collect::<Vec<i64>>();

            for (idx, p) in params.iter_mut().enumerate() {
                if idx == Computer::OUTPUT_REG[opcode] {
                    if param_modes % 10 == 2 {
                        *p += rb;
                    }
                    continue;
                }
                match param_modes % 10 {
                    0 => *p = *Computer::get_or_malloc(&mut memory, *p)?,
                    1 => (),
                    2 => *p = *Computer::get_or_malloc(&mut memory, rb + *p)?,
                    _ => return Err("Invalid parameter mode found")
                }
                param_modes /= 10;
            }

            match opcode {
                1 => *Computer::get_mut_or_malloc(&mut memory, params[2])? = params[0] + params[1],

                2 => *Computer::get_mut_or_malloc(&mut memory, params[2])? = params[0] * params[1],

                3 => {
                    let value = exec.input_rx.lock().await.recv().await.unwrap();
                    *Computer::get_mut_or_malloc(&mut memory, params[0])? = value
                },

                4 => exec.output_tx.send(params[0]).await.unwrap(),

                5 => if params[0] != 0 {
                        ip = params[1]
                            .try_into()
                            .map_err(|_| "Tried to jump to a negative address")?;
                        continue;
                    },

                6 => if params[0] == 0 {
                        ip = params[1]
                            .try_into()
                            .map_err(|_| "Tried to jump to a negative address")?;
                        continue;
                    },

                7 => *Computer::get_mut_or_malloc(&mut memory, params[2])? = (params[0] < params[1]) as i64,

                8 => *Computer::get_mut_or_malloc(&mut memory, params[2])? = (params[0] == params[1]) as i64,

                9 => rb += params[0],

                _ => break Err("Wrong opcode")
            }
            ip += nb_operands + 1;
        }

    }
}

#[cfg(test)]
mod position_mode {
    use super::*;

    #[test]
    fn halt() {
        let computer = Computer::new();

        computer.load_program("99");
        assert_eq!(computer.run(), Ok(()));
    }

    #[test]
    fn addition() {
        let computer = Computer::new();

        computer.load_program("1,0,0,0,99");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(0), Some(2));
    }

    #[test]
    fn multiplication() {
        let computer = Computer::new();

        computer.load_program("2,3,0,3,99");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(3), Some(6));

        computer.load_program("2,4,4,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(9801));
    }

    #[test]
    fn compound_add_mult() {
        let computer = Computer::new();

        computer.load_program("1,1,1,4,99,5,6,0,99");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.dump(), vec![30,1,1,4,2,5,6,0,99]);
    }

    #[test]
    fn input() {
        let computer = Computer::new();

        computer.load_program("3,0,99");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(0), Some(0x55AA));
    }

    #[test]
    fn output() {
        let computer = Computer::new();

        computer.load_program("4,3,99,21930");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0x55AA);
    }

    #[test]
    fn equal() {
        let computer = Computer::new();

        computer.load_program("3,9,8,9,10,9,4,9,99,-1,8");
        computer.input(8);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);

        computer.load_program("3,9,8,9,10,9,4,9,99,-1,8");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);
    }

    #[test]
    fn less_than() {
        let computer = Computer::new();

        computer.load_program("3,9,7,9,10,9,4,9,99,-1,8");
        computer.input(7);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);

        computer.load_program("3,9,7,9,10,9,4,9,99,-1,8");
        computer.input(8);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);

        computer.load_program("3,9,7,9,10,9,4,9,99,-1,8");
        computer.input(9);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);
    }

    #[test]
    fn jump() {
        let computer = Computer::new();

        computer.load_program("3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9");
        computer.input(0);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);

        computer.load_program("3,12,6,12,15,1,13,14,13,4,13,99,-1,0,1,9");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);
    }
}

#[cfg(test)]
mod immediate_mode {
    use super::*;

    #[test]
    fn halt() {
        let computer = Computer::new();

        computer.load_program("0099");
        assert_eq!(computer.run(), Ok(()));

        computer.load_program("1199");
        assert_eq!(computer.run(), Ok(()));
    }

    #[test]
    fn addition() {
        let computer = Computer::new();

        computer.load_program("1001,3,3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(8));

        computer.load_program("1001,3,-3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(2));

        computer.load_program("1101,3,-3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(0));
    }

    #[test]
    fn multiplication() {
        let computer = Computer::new();

        computer.load_program("1002,3,3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(15));

        computer.load_program("1002,3,-3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(-15));

        computer.load_program("1102,3,3,5,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(5), Some(9));
    }

    #[test]
    fn input() {
        let computer = Computer::new();

        computer.load_program("003,0,99");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(0), Some(0x55AA));

        computer.load_program("103,0,99");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.read(0), Some(0x55AA));
    }

    #[test]
    fn output() {
        let computer = Computer::new();

        computer.load_program("004,3,99,21930");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0x55AA);

        computer.load_program("104,3,99,21930");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 3);
    }

    #[test]
    fn equal() {
        let computer = Computer::new();

        computer.load_program("3,3,1108,-1,8,3,4,3,99");
        computer.input(8);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);

        computer.load_program("3,3,1108,-1,8,3,4,3,99");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);
    }

    #[test]
    fn less_than() {
        let computer = Computer::new();

        computer.load_program("3,3,1107,-1,8,3,4,3,99");
        computer.input(7);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);

        computer.load_program("3,3,1107,-1,8,3,4,3,99");
        computer.input(8);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);

        computer.load_program("3,3,1107,-1,8,3,4,3,99");
        computer.input(9);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);
    }

    #[test]
    fn jump() {
        let computer = Computer::new();

        computer.load_program("3,3,1105,-1,9,1101,0,0,12,4,12,99,1");
        computer.input(0);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 0);

        computer.load_program("3,3,1105,-1,9,1101,0,0,12,4,12,99,1");
        computer.input(0x55AA);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1);
    }
}

#[cfg(test)]
mod async_execution {
    use super::*;

    #[tokio::test]
    async fn halt() {
        let computer = Computer::new();

        computer.load_program("99");
        assert_eq!(computer.run_async().await.unwrap(), Ok(()));
    }

    #[tokio::test]
    async fn run_and_read() {
        let computer = Computer::new();

        computer.load_program("1,0,0,0,99");
        assert_eq!(computer.run_async().await.unwrap(), Ok(()));
        assert_eq!(computer.read(0), Some(2));
    }

    #[tokio::test]
    async fn dump() {
        let computer = Computer::new();

        computer.load_program("1,1,1,4,99,5,6,0,99");
        assert_eq!(computer.run_async().await.unwrap(), Ok(()));
        assert_eq!(computer.dump(), vec![30,1,1,4,2,5,6,0,99]);
    }

    #[tokio::test]
    async fn input() {
        let computer = Computer::new();

        computer.load_program("3,0,99");
        let r = computer.run_async();
        computer.input_async(0x55AA).await;
        assert_eq!(r.await.unwrap(), Ok(()));
        assert_eq!(computer.read(0), Some(0x55AA));
    }

    #[tokio::test]
    async fn output() {
        let computer = Computer::new();

        computer.load_program("4,3,99,21930");
        let r = computer.run_async();
        assert_eq!(computer.output_async().await.unwrap_or_default(), 0x55AA);
        assert_eq!(r.await.unwrap(), Ok(()));
    }
}

#[cfg(test)]
mod relative_mode {
    use super::*;

    #[test]
    fn relative_mode() {
        let computer = Computer::new();

        computer.load_program("109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99");
        assert_eq!(computer.run(), Ok(()));
        let mut out = Vec::new();
        while let Some(x) = computer.output() {
            out.push(x);
        }
        assert_eq!(out, vec![109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99]);
    }

    #[test]
    fn large_numbers() {
        let computer = Computer::new();

        computer.load_program("1102,34915192,34915192,7,4,7,99,0");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default().to_string().len(), 16);

        computer.load_program("104,1125899906842624,99");
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1125899906842624);
    }
}

#[cfg(test)]
mod examples {
    use super::*;

    #[test]
    fn day_5_part_2() {
        let computer = Computer::new();

        computer.load_program("3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99");
        computer.input(7);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 999);

        computer.load_program("3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99");
        computer.input(8);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1000);

        computer.load_program("3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99");
        computer.input(9);
        assert_eq!(computer.run(), Ok(()));
        assert_eq!(computer.output().unwrap_or_default(), 1001);
    }
}